//! A reference Admiralty: the smallest one that passes the suite. With a fault switched on, it
//! breaks one rule, so the suite can be shown to catch it.

use crate::admiralty::{Admiralty, GameRecord, Turn, welcome_map};
use crate::{Chart, GenError};
use geometry::DefaultMap;
use messages::harness_prelude::{
    Action, AdmiraltyChannelManager, AdmiraltyMessageManager, AdmiraltyToShip, CommsOutcome, Delivered, EndReason,
    Letter, Outcome, ShipToAdmiralty,
};
use rand::RngExt;
use shared::{Params, Round, Seed, ShipId, TurnMode, TurnToken};
use std::thread;
use views::{Rejection, RoundError};

/// One rule the reference Admiralty can be told to break.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Fault {
    NoWelcome,
    DoubleGameOver,
    BatchValidate,
    PanicOnBadToken,
    NeverReturn,
    StaleView,
}

/// The reference Admiralty, breaking no rule.
pub(super) struct Reference;

impl Admiralty for Reference {
    fn play<C: Chart>(
        seed: Seed,
        params: Params,
        mode: TurnMode,
        channels: AdmiraltyChannelManager<DefaultMap>,
    ) -> Result<(Outcome, GameRecord), GenError> {
        play_with::<C>(None, seed, params, mode, channels)
    }
}

/// One game, state shared by the round loop.
struct Game<C: Chart> {
    chart: C,
    channels: AdmiraltyChannelManager<DefaultMap>,
    record: GameRecord,
    fault: Option<Fault>,
    /// Ships already sent their `GameOver`.
    over: [bool; 6],
}

/// Plays one game, breaking the rule `fault` names, if any.
pub(super) fn play_with<C: Chart>(
    fault: Option<Fault>,
    seed: Seed,
    params: Params,
    mode: TurnMode,
    channels: AdmiraltyChannelManager<DefaultMap>,
) -> Result<(Outcome, GameRecord), GenError> {
    let chart = C::generate(seed, &params)?;
    let mut game = Game {
        chart,
        channels,
        record: GameRecord::new(seed, params, mode),
        fault,
        over: [false; 6],
    };
    if fault != Some(Fault::NoWelcome) {
        let map = welcome_map(game.chart.map());
        for ship in ShipId::ALL {
            let welcome = AdmiraltyToShip::Welcome {
                ship,
                roster: ShipId::ALL.to_vec(),
                params,
                map: map.clone(),
                weather_seed: game.chart.weather_seed(),
            };
            let _ = game.channels.send_to_ship(ship, welcome);
        }
    }
    let outcome = loop {
        if let Some(outcome) = game.round(mode) {
            break outcome;
        }
    };
    if fault == Some(Fault::NeverReturn) {
        loop {
            thread::park();
        }
    }
    Ok((outcome, game.record))
}

impl<C: Chart> Game<C> {
    /// Plays one round; returns the outcome if the game ended in it.
    fn round(&mut self, mode: TurnMode) -> Option<Outcome> {
        let round = self.chart.round();
        let mut order: Vec<ShipId> = ShipId::ALL.into_iter().filter(|s| !self.chart.is_sunken(*s)).collect();
        // provisional: Protocol 13.2 asks for a seeded permutation cycled each round; a rotation keeps it simple.
        let shift = (round as usize - 1) % order.len().max(1);
        order.rotate_left(shift);

        let mut tokens: [Option<TurnToken>; 6] = Default::default();
        if mode == TurnMode::Simultaneous {
            for &ship in &order {
                tokens[usize::from(ship.0)] = Some(self.open(ship, round));
            }
        }
        let mut rejected: [Option<Rejection>; 6] = [None; 6];
        let mut mail: Vec<(ShipId, Letter)> = Vec::new();
        let mut batch = Vec::new();
        for &ship in &order {
            if self.chart.is_sunken(ship) {
                continue;
            }
            let index = usize::from(ship.0);
            if mode == TurnMode::Sequential {
                tokens[index] = Some(self.open(ship, round));
            }
            let received = self.channels.receive_from_ship(ship);
            let (action, letters, rejection) = self.judge(ship, round, tokens[index].as_ref(), received);
            rejected[index] = rejection;
            mail.extend(letters.iter().map(|letter| (ship, letter.clone())));
            self.record.push(Turn::new(round, ship, action, letters));
            let validated = self
                .chart
                .validate(ship, &action)
                .or_else(|_| self.chart.validate(ship, &Action::Hold));
            let Ok(validated) = validated else { continue };
            if self.fault == Some(Fault::BatchValidate) {
                batch.push(validated);
                continue;
            }
            self.chart.apply(validated);
            if let Some(outcome) = self.after_apply(round) {
                return Some(outcome);
            }
        }
        for validated in batch {
            self.chart.apply(validated);
            if let Some(outcome) = self.after_apply(round) {
                return Some(outcome);
            }
        }

        let reports = self.chart.advance_round();
        for ship in ShipId::ALL.into_iter().filter(|s| !self.over[usize::from(s.0)]) {
            let mut inbox = Vec::new();
            for (from, letter) in mail.iter().filter(|(_, letter)| letter.to == ship) {
                self.chart.learn(ship, &letter.clues);
                inbox.push(Delivered {
                    round,
                    from: *from,
                    clues: letter.clues.clone(),
                    text: letter.text.clone(),
                });
            }
            let events = reports
                .iter()
                .filter(|r| r.to.contains(&ship))
                .map(|r| r.event.clone())
                .collect();
            let result = AdmiraltyToShip::RoundResult {
                round,
                events,
                inbox,
                rejected: rejected[usize::from(ship.0)],
            };
            let _ = self.channels.send_to_ship(ship, result);
        }
        let outcome = self.chart.outcome()?;
        self.end(round, &outcome);
        Some(outcome)
    }

    fn open(&mut self, ship: ShipId, round: Round) -> TurnToken {
        let token = TurnToken::new(rand::rng().random());
        let start = (self.fault == Some(Fault::StaleView))
            .then(|| C::generate(self.record.seed, &self.record.params).expect("it generated once already"));
        let view = start
            .as_ref()
            .unwrap_or(&self.chart)
            .view_for(ship)
            .expect("the Chart has a view for every Ship in ShipId::ALL");
        let open = AdmiraltyToShip::RoundOpen {
            round,
            deadline_ms: self.chart.params().round_deadline_ms,
            view,
            token: token.clone(),
        };
        let _ = self.channels.send_to_ship(ship, open);
        token
    }

    /// The action to play, the letters to relay and the rejection to report.
    fn judge(
        &self,
        ship: ShipId,
        round: Round,
        token: Option<&TurnToken>,
        received: CommsOutcome<ShipToAdmiralty>,
    ) -> (Action, Vec<Letter>, Option<Rejection>) {
        let CommsOutcome::Success(Some(submission)) = received else {
            return (Action::Hold, Vec::new(), None);
        };
        let mail = submission.check_letters();
        let ShipToAdmiralty::Submit {
            round: sent_round,
            token: sent_token,
            action,
            outbox,
        } = submission;
        if sent_round != round || Some(&sent_token) != token {
            assert!(
                self.fault != Some(Fault::PanicOnBadToken),
                "fault: panic on a bad token"
            );
            let reason = if sent_round == round {
                RoundError::StaleToken
            } else {
                RoundError::WrongRound { open: round }
            };
            return (Action::Hold, Vec::new(), Some(Rejection::RoundError(reason)));
        }
        if let Err(reason) = mail {
            return (Action::Hold, Vec::new(), Some(Rejection::MailRefused(reason)));
        }
        match self.chart.validate(ship, &action) {
            Ok(_) => (action, outbox, None),
            Err(rejection) => (Action::Hold, Vec::new(), Some(rejection)),
        }
    }

    /// Sends `GameOver` to Ships the last `apply` sank, and to all if the game ended.
    fn after_apply(&mut self, round: Round) -> Option<Outcome> {
        for ship in ShipId::ALL {
            if self.chart.is_sunken(ship) && !self.over[usize::from(ship.0)] {
                self.over[usize::from(ship.0)] = true;
                self.game_over(ship, round, EndReason::Sunk, None);
            }
        }
        let outcome = self.chart.outcome()?;
        self.end(round, &outcome);
        Some(outcome)
    }

    fn end(&mut self, round: Round, outcome: &Outcome) {
        let reason = match outcome {
            Outcome::Declared { .. } => EndReason::Declared,
            _ => EndReason::RoundCap,
        };
        for ship in ShipId::ALL {
            if !self.over[usize::from(ship.0)] {
                self.over[usize::from(ship.0)] = true;
                self.game_over(ship, round, reason, Some(outcome));
            }
        }
    }

    fn game_over(&mut self, ship: ShipId, round: Round, reason: EndReason, outcome: Option<&Outcome>) {
        let times = if self.fault == Some(Fault::DoubleGameOver) {
            2
        } else {
            1
        };
        for _ in 0..times {
            let message = AdmiraltyToShip::GameOver {
                round,
                reason,
                outcome: outcome.cloned(),
            };
            let _ = self.channels.send_to_ship(ship, message);
        }
    }
}
