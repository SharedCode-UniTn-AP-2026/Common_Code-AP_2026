//! Helpers shared by two or more Admiralty checks: the scenarios, the harness, the stub Chart and
//! the scripted Ships.

pub(crate) mod harness;
pub(crate) mod ships;
pub(crate) mod stub_chart;

use geometry::Cell;
use harness::Run;
use messages::harness_prelude::Action;
use shared::{Seed, ShipId, TurnMode};
use ships::{HOLD, Script};
use std::fmt::Debug;

/// Both turn modes; every check runs in each.
pub(crate) const MODES: [TurnMode; 2] = [TurnMode::Simultaneous, TurnMode::Sequential];

/// One game setup: a name, a fixed seed (so failures reproduce) and a script per Ship.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Scenario {
    pub(crate) name: &'static str,
    pub(crate) seed: Seed,
    pub(crate) scripts: [Script; 6],
}

/// Every Ship plays `Hold`.
pub(crate) const CALM: Scenario = Scenario {
    name: "Calm",
    seed: 1,
    scripts: [HOLD; 6],
};

/// Ship 4's thread is dead before the game; Ship 5 never answers.
pub(crate) const STRAGGLERS: Scenario = Scenario {
    name: "Stragglers",
    seed: 2,
    scripts: [HOLD, HOLD, HOLD, HOLD, Script::Dead, Script::Silent],
};

/// Ships 0 to 4 each break one rule every round; Ship 5 plays `Hold`.
///
/// shortcut: no forged-token Ship yet, because `TurnToken` exposes no value to forge from; add one
/// when `TurnToken` is updated.
pub(crate) const HOSTILE: Scenario = Scenario {
    name: "Hostile",
    seed: 3,
    scripts: [
        Script::OnTime(|_| Action::Move {
            to: Cell { q: 0, r: 0 },
        }),
        Script::StaleToken,
        Script::TooManyLetters,
        Script::TooManyClues,
        Script::TooManyCharacters,
        HOLD,
    ],
};

/// Ship 0 writes to Ship 1 every round.
pub(crate) const POST: Scenario = Scenario {
    name: "Post",
    seed: 4,
    scripts: [Script::Mailer(ShipId(1)), HOLD, HOLD, HOLD, HOLD, HOLD],
};

/// Ship 3 declares in round 2.
pub(crate) const TREASURE: Scenario = Scenario {
    name: "Treasure",
    seed: 5,
    scripts: [
        HOLD,
        HOLD,
        HOLD,
        Script::OnTime(|round| if round == 2 { Action::Declare } else { Action::Hold }),
        HOLD,
        HOLD,
    ],
};

/// Ship 0 sinks Ship 1 in round 1.
pub(crate) const BROADSIDE: Scenario = Scenario {
    name: "Broadside",
    seed: 6,
    scripts: [
        Script::OnTime(|round| {
            if round == 1 {
                Action::Bombard { target: ShipId(1) }
            } else {
                Action::Hold
            }
        }),
        HOLD,
        HOLD,
        HOLD,
        HOLD,
        HOLD,
    ],
};

/// Fails a check, naming the game, the Ship and its script, what was expected, what was found,
/// and the last five messages the Ship received.
///
/// # Panics
///
/// Always.
pub(crate) fn fail(run: &Run, ship: ShipId, expected: &str, actual: impl Debug) -> ! {
    let index = usize::from(ship.0);
    let transcript = &run.transcripts[index];
    let last = &transcript[transcript.len().saturating_sub(5)..];
    panic!(
        "{}\nShip {} ({:?}): expected {expected}, found {actual:?}\nlast messages received: {last:#?}",
        run.line(),
        ship.0,
        run.scenario.scripts[index],
    )
}
