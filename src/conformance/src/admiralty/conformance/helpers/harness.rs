//! Runs one game of a team's Admiralty against the stub Chart and six scripted Ships.

use super::Scenario;
use super::ships::{Script, sail};
use super::stub_chart::StubChart;
use crate::admiralty::{Admiralty, GameRecord};
use geometry::DefaultMap;
use messages::harness_prelude::{AdmiraltyToShip, Outcome, generate_all_channel_managers};
use shared::{Params, ShipId, TurnMode};
use std::any::Any;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

/// Messages a Ship with a drained inbox can have waiting at once, with margin.
const CHANNEL_CAPACITY: usize = 8;

/// Extra time on top of the longest legitimate game.
const MARGIN_MS: u64 = 2000;

/// The inputs and results of one game.
pub(crate) struct Run {
    pub(crate) scenario: Scenario,
    pub(crate) params: Params,
    pub(crate) mode: TurnMode,
    pub(crate) outcome: Outcome,
    pub(crate) record: GameRecord,
    /// Every message each Ship received, indexed by `ShipId`; empty for a `Dead` Ship.
    pub(crate) transcripts: [Vec<AdmiraltyToShip<DefaultMap>>; 6],
}

impl Run {
    /// The line that identifies this game in failure messages.
    pub(crate) fn line(&self) -> String {
        line(&self.scenario, &self.params, self.mode)
    }
}

fn line(scenario: &Scenario, params: &Params, mode: TurnMode) -> String {
    format!(
        "[conformance] admiralty scenario={} seed={} mode={mode:?} params={params:?}",
        scenario.name, scenario.seed
    )
}

/// The longest a game may take: every round, each of six Ships waits its whole deadline (the
/// Sequential worst case), plus a margin.
fn budget(params: &Params) -> Duration {
    let rounds = u64::from(params.round_cap) + 1;
    let ms = rounds
        .saturating_mul(u64::from(params.round_deadline_ms))
        .saturating_mul(6)
        .saturating_add(MARGIN_MS);
    Duration::from_millis(ms)
}

fn panic_text(payload: &(dyn Any + Send)) -> &str {
    payload
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("<non-text panic>")
}

/// Plays `scenario` with Admiralty `A`.
///
/// # Panics
///
/// Panics, naming the game, if the Admiralty panics, returns an error, does not finish within
/// [`budget`], or keeps a Ship's channel open after returning.
pub(crate) fn run<A: Admiralty>(scenario: &Scenario, params: Params, mode: TurnMode) -> Run {
    let line = line(scenario, &params, mode);
    eprintln!("{line}");

    let (admiralty, mut ships, cartographer) = generate_all_channel_managers::<DefaultMap>(CHANNEL_CAPACITY);
    // The Cartographer is optional (Protocol 10.2): the suite plays without one.
    drop(cartographer);

    let (ship_tx, ship_rx) = mpsc::channel();
    let mut sailing = 0;
    for (ship, script) in ShipId::ALL.into_iter().zip(scenario.scripts) {
        let channels = ships.remove(&ship).expect("one channel manager per Ship");
        if matches!(script, Script::Dead) {
            drop(channels);
            continue;
        }
        let tx = ship_tx.clone();
        sailing += 1;
        thread::spawn(move || {
            let received = sail(script, ship, &channels);
            drop(channels);
            let _ = tx.send((ship, received));
        });
    }

    let (result_tx, result_rx) = mpsc::channel();
    let seed = scenario.seed;
    let handle = thread::spawn(move || {
        let _ = result_tx.send(A::play::<StubChart>(seed, params, mode, admiralty));
    });

    let budget = budget(&params);
    let started = Instant::now();
    let (outcome, record) = match result_rx.recv_timeout(budget) {
        Ok(Ok(result)) => result,
        Ok(Err(error)) => panic!("{line}\nthe Admiralty returned an error: {error}"),
        Err(RecvTimeoutError::Timeout) => {
            panic!("{line}\nthe Admiralty did not finish within {} ms", budget.as_millis())
        }
        Err(RecvTimeoutError::Disconnected) => {
            let text = match handle.join() {
                Err(payload) => panic_text(payload.as_ref()).to_owned(),
                Ok(()) => "it ended without a result".to_owned(),
            };
            panic!("{line}\nthe Admiralty panicked: {text}")
        }
    };

    let mut transcripts: [Vec<AdmiraltyToShip<DefaultMap>>; 6] = Default::default();
    for _ in 0..sailing {
        let left = budget
            .saturating_sub(started.elapsed())
            .max(Duration::from_millis(MARGIN_MS));
        match ship_rx.recv_timeout(left) {
            Ok((ship, received)) => transcripts[usize::from(ship.0)] = received,
            Err(error) => panic!("{line}\nthe Admiralty returned but a Ship's channel is still open ({error})"),
        }
    }

    Run {
        scenario: *scenario,
        params,
        mode,
        outcome,
        record,
        transcripts,
    }
}
