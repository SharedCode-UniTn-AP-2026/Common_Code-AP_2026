use crossbeam_channel::{Receiver, RecvError, RecvTimeoutError, TryRecvError, TrySendError, never, select_biased};
use geometry::Map;
use logging::{Dir, Fields, LogContext, Loggable, Source, warn};
use shared::ShipId;
use std::time::{Duration, Instant};

use crate::{
    api::{
        admiralty::{
            AdmiraltyChannelManager, OpenRound, ShipOrCartographer, admirality_definitions::AdmiraltyMessageManager,
        },
        log_context,
    },
    channels::channel_types::SentSubmission,
    messages::{
        communication_utils::CommsOutcome,
        message_types::{AdmiraltyToCartographer, AdmiraltyToShip, CartographerToAdmiralty, ShipToAdmiralty},
    },
};

impl<T: Map + Clone + PartialEq + Send> AdmiraltyMessageManager<T> for AdmiraltyChannelManager<T> {
    fn send_to_ship(&mut self, ship_id: ShipId, message: AdmiraltyToShip<T>) -> CommsOutcome<AdmiraltyToShip<T>> {
        let ctx = log_context(Source::Admiralty, Dir::Send, message.round(), Some(ship_id));
        if let Some(channel) = self.ship_channels.get(&ship_id) {
            message.log(ctx);
            let open_round = OpenRound::starting_now(&message);
            if open_round.is_some() && !channel.tx.is_full() {
                for _ in 0..channel.rx.len() {
                    if channel.rx.try_recv().is_err() {
                        break;
                    }
                }
            }
            match channel.tx.try_send(message) {
                Ok(()) => {
                    if let Some(open_round) = open_round {
                        self.open_rounds.insert(ship_id, open_round);
                    }
                    CommsOutcome::Success(None)
                }
                Err(TrySendError::Full(_)) => {
                    warn(ctx, Fields::default(), "Channel to ship is full. Message dropped.");
                    CommsOutcome::Full
                }
                Err(TrySendError::Disconnected(_)) => {
                    warn(ctx, Fields::default(), "Channel to ship is disconnected.");
                    self.remove_ship(ship_id);
                    CommsOutcome::NonExistent
                }
            }
        } else {
            warn(
                ctx,
                Fields::default(),
                "Tried to send message to a ship with a non-existing id.",
            );
            CommsOutcome::NonExistent
        }
    }

    fn receive_from_ship(&mut self, ship_id: ShipId) -> CommsOutcome<ShipToAdmiralty> {
        let Some(submissions) = self.submissions_from(ship_id) else {
            return CommsOutcome::NonExistent;
        };
        let open_round = self.open_rounds.remove(&ship_id);
        let deadline = open_round.map_or_else(Instant::now, |open_round| open_round.deadline);

        let mut discarded = Discarded::default();
        let outcome = loop {
            if Instant::now() >= deadline {
                break receive_queued(&submissions, open_round, &mut discarded);
            }
            match submissions.recv_deadline(deadline) {
                Ok(submission) => {
                    if let Some(message) = discarded.accept(open_round, submission) {
                        break CommsOutcome::Success(Some(message));
                    }
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break CommsOutcome::NonExistent,
            }
        };
        self.finish_receive(ship_id, open_round, discarded, &outcome);
        outcome
    }

    fn receive_from_ship_or_cartographer(&mut self, ship_id: ShipId) -> CommsOutcome<ShipOrCartographer> {
        let Some(submissions) = self.submissions_from(ship_id) else {
            return CommsOutcome::NonExistent;
        };
        let mut commands = self
            .cartographer_channel
            .as_ref()
            .map_or_else(never, |channel| channel.rx.clone());
        let open_round = self.open_rounds.get(&ship_id).copied();
        let deadline = open_round.map_or_else(Instant::now, |open_round| open_round.deadline);

        let mut discarded = Discarded::default();
        let outcome = loop {
            let now = Instant::now();
            if now >= deadline {
                break receive_queued(&submissions, open_round, &mut discarded);
            }
            let command = select_biased! {
                recv(submissions) -> submission => match submission {
                    Ok(submission) => match discarded.accept(open_round, submission) {
                        Some(message) => break CommsOutcome::Success(Some(message)),
                        None => commands.try_recv().ok(),
                    },
                    Err(RecvError) => break CommsOutcome::NonExistent,
                },
                recv(commands) -> command => {
                    if command.is_err() {
                        self.disconnect_cartographer::<()>(log_context(Source::Admiralty, Dir::Recv, None, None));
                        commands = never();
                    }
                    command.ok()
                }
                default(deadline - now) => None,
            };
            if let Some(command) = command {
                discarded.warn(ship_id, open_round);
                command.log(log_context(Source::Admiralty, Dir::Recv, None, command.ship()));
                return CommsOutcome::Success(Some(ShipOrCartographer::Cartographer(command)));
            }
        };
        self.open_rounds.remove(&ship_id);
        self.finish_receive(ship_id, open_round, discarded, &outcome);
        match outcome {
            CommsOutcome::Success(message) => CommsOutcome::Success(message.map(ShipOrCartographer::Ship)),
            CommsOutcome::Full => CommsOutcome::Full,
            CommsOutcome::TimeOut => CommsOutcome::TimeOut,
            CommsOutcome::NonExistent => CommsOutcome::NonExistent,
        }
    }

    fn extend_deadlines(&mut self, by: Duration) {
        let now = Instant::now();
        for open_round in self.open_rounds.values_mut() {
            if let Some(extended) = open_round.deadline.checked_add(by)
                && extended >= now
            {
                open_round.deadline = extended;
            }
        }
    }

    fn send_to_cartographer(&mut self, message: AdmiraltyToCartographer) -> CommsOutcome<AdmiraltyToCartographer> {
        let Some(channel) = &self.cartographer_channel else {
            return CommsOutcome::NonExistent;
        };
        let ctx = log_context(Source::Admiralty, Dir::Send, Some(message.round()), None);
        message.log(ctx);
        match channel.tx.try_send(message) {
            Ok(()) => CommsOutcome::Success(None),
            Err(TrySendError::Full(_)) => {
                warn(
                    ctx,
                    Fields::default(),
                    "Channel to cartographer is full. Message dropped.",
                );
                CommsOutcome::Full
            }
            Err(TrySendError::Disconnected(_)) => self.disconnect_cartographer(ctx),
        }
    }

    fn try_receive_from_cartographer(&mut self) -> CommsOutcome<CartographerToAdmiralty> {
        let Some(channel) = &self.cartographer_channel else {
            return CommsOutcome::NonExistent;
        };
        match channel.rx.try_recv() {
            Ok(message) => Self::received_from_cartographer(message),
            Err(TryRecvError::Empty) => CommsOutcome::Success(None),
            Err(TryRecvError::Disconnected) => {
                self.disconnect_cartographer(log_context(Source::Admiralty, Dir::Recv, None, None))
            }
        }
    }

    fn wait_receive_from_cartographer(&mut self) -> CommsOutcome<CartographerToAdmiralty> {
        let Some(channel) = &self.cartographer_channel else {
            return CommsOutcome::NonExistent;
        };
        match channel.rx.recv() {
            Ok(message) => Self::received_from_cartographer(message),
            Err(RecvError) => self.disconnect_cartographer(log_context(Source::Admiralty, Dir::Recv, None, None)),
        }
    }
}

impl<T: Map + Clone + PartialEq + Send> AdmiraltyChannelManager<T> {
    fn submissions_from(&self, ship_id: ShipId) -> Option<Receiver<SentSubmission>> {
        let submissions = self.ship_channels.get(&ship_id).map(|channel| channel.rx.clone());
        if submissions.is_none() {
            warn(
                log_context(Source::Admiralty, Dir::Recv, None, Some(ship_id)),
                Fields::default(),
                "Tried to receive message from a ship with a non-existing id.",
            );
        }
        submissions
    }

    /// Logs the end of a wait on a Ship, and removes the Ship if it has disconnected.
    fn finish_receive(
        &mut self,
        ship_id: ShipId,
        open_round: Option<OpenRound>,
        discarded: Discarded,
        outcome: &CommsOutcome<ShipToAdmiralty>,
    ) {
        discarded.warn(ship_id, open_round);
        let ctx = receive_context(ship_id, open_round);
        match outcome {
            CommsOutcome::Success(Some(message)) => message.log(ctx),
            CommsOutcome::NonExistent => {
                warn(ctx, Fields::default(), "Channel from ship is disconnected.");
                self.remove_ship(ship_id);
            }
            _ => {}
        }
    }

    fn received_from_cartographer(message: CartographerToAdmiralty) -> CommsOutcome<CartographerToAdmiralty> {
        message.log(log_context(Source::Admiralty, Dir::Recv, None, message.ship()));
        CommsOutcome::Success(Some(message))
    }

    fn disconnect_cartographer<M>(&mut self, ctx: LogContext) -> CommsOutcome<M> {
        warn(
            ctx,
            Fields::default(),
            "Channel to cartographer is disconnected. The game continues without it.",
        );
        self.cartographer_channel = None;
        CommsOutcome::NonExistent
    }
}

/// Submissions that a receive call took from the queue without returning them.
#[derive(Clone, Copy, Default)]
struct Discarded {
    other_round: usize,
    late: usize,
}

impl Discarded {
    /// Returns the message if it is for the open round and was sent by its deadline, and counts it otherwise.
    fn accept(&mut self, open_round: Option<OpenRound>, submission: SentSubmission) -> Option<ShipToAdmiralty> {
        let Some(open_round) = open_round.filter(|open_round| open_round.round == submission.message().round()) else {
            self.other_round += 1;
            return None;
        };
        if submission.sent_at() > open_round.deadline {
            self.late += 1;
            return None;
        }
        Some(submission.into_message())
    }

    fn warn(self, ship_id: ShipId, open_round: Option<OpenRound>) {
        let ctx = receive_context(ship_id, open_round);
        if self.other_round > 0 {
            warn(
                ctx,
                Fields::default(),
                format!(
                    "Discarded {} submissions that were not for the open round.",
                    self.other_round
                ),
            );
        }
        if self.late > 0 {
            warn(
                ctx,
                Fields::default(),
                format!("Discarded {} submissions sent after the deadline.", self.late),
            );
        }
    }
}

/// Looks for the submission of the open round among those queued at the moment of the call.
fn receive_queued(
    submissions: &Receiver<SentSubmission>,
    open_round: Option<OpenRound>,
    discarded: &mut Discarded,
) -> CommsOutcome<ShipToAdmiralty> {
    for _ in 0..=submissions.len() {
        match submissions.try_recv() {
            Ok(submission) => {
                if let Some(message) = discarded.accept(open_round, submission) {
                    return CommsOutcome::Success(Some(message));
                }
            }
            Err(TryRecvError::Empty) => break,
            Err(TryRecvError::Disconnected) => return CommsOutcome::NonExistent,
        }
    }
    CommsOutcome::TimeOut
}

fn receive_context(ship_id: ShipId, open_round: Option<OpenRound>) -> LogContext {
    let round = open_round.map(|open_round| open_round.round);
    log_context(Source::Admiralty, Dir::Recv, round, Some(ship_id))
}
