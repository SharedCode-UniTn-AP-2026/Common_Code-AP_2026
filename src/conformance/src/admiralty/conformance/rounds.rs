use super::all::require;
use super::helpers::harness::{Run, run};
use super::helpers::ships::Script;
use super::helpers::{CALM, MODES, STRAGGLERS, fail};
use crate::admiralty::Admiralty;
use messages::harness_prelude::{Action, AdmiraltyToShip};
use shared::{Params, ShipId};

/// Every round opens with one `RoundOpen` per afloat Ship, carrying the game's deadline, and
/// closes with one `RoundResult` for the same round, rounds 1 to `round_cap` in order
/// (**Protocol 7.1, 7.2**). A Ship whose thread is dead or that never answers does not stop the
/// game, and its turns are recorded as `Hold`. The record holds one turn per Ship per round
/// (**Protocol 7.2, 12.4**).
///
/// # Panics
///
/// Panics if `params` is below the suite's minimums, or if the check fails.
pub fn rounds<A: Admiralty>(params: Params) {
    require(&params);
    for scenario in [CALM, STRAGGLERS] {
        for mode in MODES {
            let run = run::<A>(&scenario, params, mode);
            for ship in ShipId::ALL {
                let script = scenario.scripts[usize::from(ship.0)];
                if !matches!(script, Script::Dead) {
                    check_sequence(&run, ship);
                }
                check_record(&run, ship, matches!(script, Script::Dead | Script::Silent));
            }
        }
    }
}

/// `Welcome`, then `RoundOpen(r)` and `RoundResult(r)` for every round, then `GameOver`.
fn check_sequence(run: &Run, ship: ShipId) {
    let transcript = &run.transcripts[usize::from(ship.0)];
    let rounds = transcript.len().saturating_sub(2) / 2;
    if transcript.len() != 2 + 2 * run.params.round_cap as usize || rounds == 0 {
        fail(
            run,
            ship,
            &format!(
                "{} messages (Welcome, two per round, GameOver)",
                2 + 2 * run.params.round_cap
            ),
            transcript.len(),
        );
    }
    for (pair, round) in transcript[1..transcript.len() - 1].chunks(2).zip(1..) {
        match &pair[0] {
            AdmiraltyToShip::RoundOpen {
                round: r, deadline_ms, ..
            } if *r == round && *deadline_ms == run.params.round_deadline_ms => {}
            other => fail(
                run,
                ship,
                &format!("RoundOpen for round {round} with the game's deadline"),
                other,
            ),
        }
        match &pair[1] {
            AdmiraltyToShip::RoundResult { round: r, .. } if *r == round => {}
            other => fail(run, ship, &format!("RoundResult for round {round}"), other),
        }
    }
}

/// One turn for `ship` in every round; `Hold` if it never answers.
fn check_record(run: &Run, ship: ShipId, holds: bool) {
    let turns: Vec<_> = run.record.turns.iter().filter(|turn| turn.ship == ship).collect();
    let rounds: Vec<_> = turns.iter().map(|turn| turn.round).collect();
    if rounds != (1..=run.params.round_cap).collect::<Vec<_>>() {
        fail(run, ship, "one recorded turn per round, in order", rounds);
    }
    if holds && let Some(turn) = turns.iter().find(|turn| turn.action != Action::Hold) {
        fail(run, ship, "Hold recorded for a Ship that never answered", turn);
    }
}
