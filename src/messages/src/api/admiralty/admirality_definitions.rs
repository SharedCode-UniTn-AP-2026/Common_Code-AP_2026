use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use geometry::Map;
use shared::{Round, ShipId};

use crate::channels::channel_types::{AdmiraltyToCartographerChannel, AdmiraltyToShipChannel};
use crate::messages::message_types::{
    AdmiraltyToCartographer, AdmiraltyToShip, CartographerToAdmiralty, ShipToAdmiralty,
};

pub use crate::channels::channel_management::CapacityManager;
pub use crate::messages::communication_utils::CommsOutcome;

/// Defines the Admiralty side of the messaging protocol.
///
/// Implementations manage direct Ship communication, submissions for open rounds,
/// and communication with the Cartographer.
pub trait AdmiraltyMessageManager<T: Map + Clone + PartialEq + Send> {
    /// Sends a message to one Ship.
    ///
    /// Sending `RoundOpen` also starts that Ship's submission deadline. A disconnected
    /// Ship is removed from the Admiralty's channel map.
    ///
    /// Before a `RoundOpen` is sent, the submissions the Ship left queued from earlier rounds
    /// are discarded, so they do not take the place of the next round's submission. The
    /// Protocol asks for this ("Deadlines"), so an Admiralty does not need to drain the channel
    /// itself. A `RoundOpen` that returns `Full` leaves the queue untouched. Those discarded
    /// submissions are not logged.
    ///
    /// # Arguments
    ///
    /// * `ship_id` - Identifier of the destination Ship.
    /// * `message` - Message to send.
    ///
    /// # Returns
    ///
    /// * `CommsOutcome::Success(None)` when the message was sent.
    /// * `CommsOutcome::Full` when the destination channel has no available buffer slot.
    /// * `CommsOutcome::NonExistent` when the Ship identifier is unknown or disconnected.
    fn send_to_ship(&mut self, ship_id: ShipId, message: AdmiraltyToShip<T>) -> CommsOutcome<AdmiraltyToShip<T>>;

    /// Receives a Ship's submission for its open round.
    ///
    /// Submissions for another round, and submissions sent after the deadline, are discarded. A
    /// submission sent in time is accepted even when this method is called after the deadline, so
    /// the Admiralty can read the Ships one at a time. Waiting stops at the open-round deadline.
    /// Once the deadline has passed, the method examines only the submissions queued at the
    /// moment of the call, so a Ship that keeps sending cannot delay the return. When
    /// submissions were discarded, one `WARN` line counts those for another round and one counts
    /// the late ones. A disconnected Ship is removed from the Admiralty's channel map.
    ///
    /// A submission is timed just before it enters the channel. If the Ship's thread is
    /// suspended between the two, a submission timed before the deadline can arrive just after
    /// it. It is then accepted if the Admiralty reads the queue later, and missed if the
    /// Admiralty has already returned `TimeOut`.
    ///
    /// # Arguments
    ///
    /// * `ship_id` - Identifier of the submitting Ship.
    ///
    /// # Returns
    ///
    /// * `CommsOutcome::Success(Some(message))` for a submission matching the open round.
    /// * `CommsOutcome::TimeOut` when the deadline passes or no round is open.
    /// * `CommsOutcome::NonExistent` when the Ship identifier is unknown or disconnected.
    fn receive_from_ship(&mut self, ship_id: ShipId) -> CommsOutcome<ShipToAdmiralty>;

    /// Waits for a Ship's submission or a Cartographer command, whichever arrives first.
    ///
    /// Submissions are handled as in [`receive_from_ship`](Self::receive_from_ship), with the
    /// same deadline. A command leaves the round open and does not move the deadline, so the next
    /// call continues the wait. If a submission for the open round is first in the queue when a
    /// command is also waiting, the submission is returned and the command stays queued. Once the
    /// deadline has passed, commands also stay queued, for
    /// [`try_receive_from_cartographer`](Self::try_receive_from_cartographer). If the Cartographer
    /// disconnects, the wait continues on the Ship alone.
    ///
    /// Commands are returned without being applied. In particular:
    ///
    /// * `ExpireTurn` for `ship_id`: record `Action::Hold` and stop waiting for that Ship.
    /// * `ExpireTurn` for another Ship whose submission is still awaited: record `Action::Hold` and
    ///   do not wait for that Ship, because the command is returned only once. This applies even
    ///   if its submission is already queued, since the Admiralty has not read it.
    /// * `ExpireTurn` for a Ship whose round is not open, or whose submission was already
    ///   received: ignore it.
    /// * `ExpireTurn` carries no round, so one left over from an earlier turn would expire the
    ///   next. Read the queued commands with `try_receive_from_cartographer`, ignore any
    ///   `ExpireTurn` and apply the others. Do this before each `RoundOpen` in Sequential mode,
    ///   and once before the first `RoundOpen` of the round in Simultaneous mode.
    /// * `Pause` does not stop the deadlines by itself. Wait for `Resume`, then call
    ///   [`extend_deadlines`](Self::extend_deadlines) with the length of the pause.
    ///
    /// # Arguments
    ///
    /// * `ship_id` - Identifier of the submitting Ship.
    ///
    /// # Returns
    ///
    /// * `CommsOutcome::Success(Some(ShipOrCartographer::Ship(message)))` for a submission
    ///   matching the open round.
    /// * `CommsOutcome::Success(Some(ShipOrCartographer::Cartographer(message)))` for a command.
    /// * `CommsOutcome::TimeOut` when the deadline passes or no round is open.
    /// * `CommsOutcome::NonExistent` when the Ship identifier is unknown or disconnected.
    ///
    /// # Examples
    ///
    /// Waits for one Ship, and handles `ExpireTurn`, `Pause`, `Resume` and `Step` in the meantime.
    ///
    /// ```
    /// use std::collections::BTreeSet;
    /// use std::time::Instant;
    ///
    /// use ap_2026_common_code_messages::harness_prelude::*;
    /// use geometry::Map;
    /// use shared::ShipId;
    ///
    /// /// Returns `None` when the Ship's action is `Hold`.
    /// ///
    /// /// `awaited` holds the Ships whose round is open and whose submission was not received yet.
    /// /// The Admiralty adds a Ship to it after sending its `RoundOpen`.
    /// /// `later` collects the commands to apply once the round is over.
    /// fn wait_for_submission<T: Map + Clone + PartialEq + Send>(
    ///     admiralty: &mut impl AdmiraltyMessageManager<T>,
    ///     ship_id: ShipId,
    ///     awaited: &mut BTreeSet<ShipId>,
    ///     later: &mut Vec<CartographerToAdmiralty>,
    /// ) -> Option<ShipToAdmiralty> {
    ///     while awaited.contains(&ship_id) {
    ///         match admiralty.receive_from_ship_or_cartographer(ship_id) {
    ///             CommsOutcome::Success(Some(ShipOrCartographer::Ship(submission))) => {
    ///                 awaited.remove(&ship_id);
    ///                 return Some(submission);
    ///             }
    ///             CommsOutcome::Success(Some(ShipOrCartographer::Cartographer(command))) => match command {
    ///                 CartographerToAdmiralty::ExpireTurn { ship } => {
    ///                     awaited.remove(&ship);
    ///                 }
    ///                 CartographerToAdmiralty::Pause => wait_for_resume(admiralty, awaited, later),
    ///                 command => later.push(command),
    ///             },
    ///             _ => {
    ///                 awaited.remove(&ship_id);
    ///             }
    ///         }
    ///     }
    ///     None
    /// }
    ///
    /// /// Returns when the game resumes, with the deadlines moved by the length of the pause.
    /// fn wait_for_resume<T: Map + Clone + PartialEq + Send>(
    ///     admiralty: &mut impl AdmiraltyMessageManager<T>,
    ///     awaited: &mut BTreeSet<ShipId>,
    ///     later: &mut Vec<CartographerToAdmiralty>,
    /// ) {
    ///     let paused_at = Instant::now();
    ///     // Any other outcome means that the Cartographer has disconnected, so the game resumes.
    ///     while let CommsOutcome::Success(Some(command)) = admiralty.wait_receive_from_cartographer() {
    ///         match command {
    ///             CartographerToAdmiralty::Resume => break,
    ///             CartographerToAdmiralty::Step => {
    ///                 // Finish the open round, then pause again.
    ///                 later.push(CartographerToAdmiralty::Pause);
    ///                 break;
    ///             }
    ///             CartographerToAdmiralty::Pause => {}
    ///             CartographerToAdmiralty::ExpireTurn { ship } => {
    ///                 awaited.remove(&ship);
    ///             }
    ///             command => later.push(command),
    ///         }
    ///     }
    ///     admiralty.extend_deadlines(paused_at.elapsed());
    /// }
    /// ```
    fn receive_from_ship_or_cartographer(&mut self, ship_id: ShipId) -> CommsOutcome<ShipOrCartographer>;

    /// Moves the deadlines of the open rounds forward by `by`.
    ///
    /// Call it when the game resumes, with the time elapsed since the pause began, so the pause
    /// does not use up the Ships' time. Rounds whose deadline had already passed `by` ago, when the
    /// pause began, keep their deadline. The Ships are not told about the new deadline.
    ///
    /// [`receive_from_ship_or_cartographer`](Self::receive_from_ship_or_cartographer) has an
    /// example that handles `Pause` and `Resume`.
    ///
    /// # Arguments
    ///
    /// * `by` - Length of the pause. A deadline that would be too far away for an [`Instant`] is
    ///   left unchanged.
    fn extend_deadlines(&mut self, by: Duration);

    /// Sends a message to the Cartographer.
    ///
    /// # Arguments
    ///
    /// * `message` - Message to send.
    ///
    /// # Returns
    ///
    /// * `CommsOutcome::Success(None)` when the message was sent.
    /// * `CommsOutcome::Full` when the channel has no available buffer slot.
    /// * `CommsOutcome::NonExistent` when the Cartographer is disconnected.
    fn send_to_cartographer(&mut self, message: AdmiraltyToCartographer) -> CommsOutcome<AdmiraltyToCartographer>;

    /// Attempts to receive the next queued Cartographer message.
    ///
    /// This is intended for use while the game is running.
    ///
    /// # Returns
    ///
    /// * `CommsOutcome::Success(Some(message))` when a message was received.
    /// * `CommsOutcome::Success(None)` when no message was queued.
    /// * `CommsOutcome::NonExistent` when the Cartographer has disconnected.
    fn try_receive_from_cartographer(&mut self) -> CommsOutcome<CartographerToAdmiralty>;

    /// Blocks until the Cartographer sends a message or disconnects.
    ///
    /// Intended to be called while the game is paused.
    ///
    /// # Returns
    ///
    /// * `CommsOutcome::Success(Some(message))` when a message was received.
    /// * `CommsOutcome::NonExistent` when the Cartographer disconnected; the game should resume.
    fn wait_receive_from_cartographer(&mut self) -> CommsOutcome<CartographerToAdmiralty>;
}

/// A message returned by [`AdmiraltyMessageManager::receive_from_ship_or_cartographer`].
#[derive(Debug, PartialEq, Clone)]
pub enum ShipOrCartographer {
    /// The Ship's submission for its open round.
    Ship(ShipToAdmiralty),
    /// A command from the Cartographer. The Ship's round is still open.
    Cartographer(CartographerToAdmiralty),
}

/// # Admiralty channel manager
///
/// Manages the channels used by the Admiralty to communicate with Ships and
/// the Cartographer.
///
/// Stores:
///
/// - A [`BTreeMap`] from each [`ShipId`] to that Ship's communication channel.
/// - The communication channel for the Cartographer.
/// - Each Ship's currently open round and its submission deadline.
/// - The maximum buffer capacity of the communication channels.
pub struct AdmiraltyChannelManager<T: Map + Clone + PartialEq + Send> {
    /// A `BTreeMap` that maps a `ShipId` to its respective channels that allow the Admiralty to communicate with that Ship.
    pub(super) ship_channels: BTreeMap<ShipId, AdmiraltyToShipChannel<T>>,

    /// A channel that allows the Admiralty to communicate with the Cartographer.
    /// `None` once the Cartographer has disconnected.
    pub(super) cartographer_channel: Option<AdmiraltyToCartographerChannel>,

    /// The round opened by the last `RoundOpen` sent to each Ship, until its submission is received.
    pub(super) open_rounds: BTreeMap<ShipId, OpenRound>,

    /// Maximum capacity of the channels used for communication between the Admiralty and the Ships or the Cartographer.
    pub(super) channel_capacity: usize,
}

/// A round opened for a Ship and the moment its submission stops being accepted.
#[derive(Clone, Copy)]
pub(super) struct OpenRound {
    pub(super) round: Round,
    pub(super) deadline: Instant,
}

impl OpenRound {
    /// Starts the deadline of `message` if it is a `RoundOpen`.
    pub(super) fn starting_now<T: Map + Clone + PartialEq + Send>(message: &AdmiraltyToShip<T>) -> Option<Self> {
        match message {
            AdmiraltyToShip::RoundOpen { round, deadline_ms, .. } => Some(OpenRound {
                round: *round,
                deadline: Instant::now() + Duration::from_millis(u64::from(*deadline_ms)),
            }),
            _ => None,
        }
    }
}
