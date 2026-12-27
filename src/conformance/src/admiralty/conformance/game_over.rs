use super::all::require;
use super::helpers::harness::{Run, run};
use super::helpers::ships::Script;
use super::helpers::{BROADSIDE, CALM, MODES, STRAGGLERS, TREASURE, fail};
use crate::admiralty::Admiralty;
use messages::harness_prelude::{AdmiraltyToShip, EndReason, Outcome};
use shared::{Params, Round, ShipId};

/// Every Ship whose thread is alive receives exactly one `GameOver`, as its last message
/// (**Protocol 7.1**):
///
/// - at the round cap: reason `RoundCap`, round `round_cap`, and the returned `Outcome`;
/// - after a correct declaration in round 2: reason `Declared`, round 2, the returned `Outcome`
///   naming the winner, and no `RoundResult` for round 2;
/// - a Ship sunk in round 1: reason `Sunk`, round 1, no outcome, and no `RoundResult` for round 1;
///   the others play on to the round cap.
///
/// A Ship receives `GameOver` directly after the `apply` that ends its game; which message comes
/// before it in Sequential mode depends on whether its turn had come, so it is not checked.
///
/// # Panics
///
/// Panics if `params` is below the suite's minimums, or if the check fails.
pub fn game_over<A: Admiralty>(params: Params) {
    require(&params);
    let cap = params.round_cap;
    for mode in MODES {
        for scenario in [CALM, STRAGGLERS] {
            let game = run::<A>(&scenario, params, mode);
            if !matches!(game.outcome, Outcome::RoundCap { .. }) {
                fail(&game, ShipId(0), "a RoundCap outcome", &game.outcome);
            }
            for ship in ShipId::ALL {
                if !matches!(scenario.scripts[usize::from(ship.0)], Script::Dead) {
                    check(&game, ship, cap, EndReason::RoundCap, Some(&game.outcome));
                }
            }
        }

        let game = run::<A>(&TREASURE, params, mode);
        if !matches!(game.outcome, Outcome::Declared { winner: ShipId(3), .. }) {
            fail(&game, ShipId(3), "a Declared outcome won by Ship 3", &game.outcome);
        }
        for ship in ShipId::ALL {
            check(&game, ship, 2, EndReason::Declared, Some(&game.outcome));
        }

        let game = run::<A>(&BROADSIDE, params, mode);
        check(&game, ShipId(1), 1, EndReason::Sunk, None);
        for ship in ShipId::ALL.into_iter().filter(|ship| *ship != ShipId(1)) {
            check(&game, ship, cap, EndReason::RoundCap, Some(&game.outcome));
        }
    }
}

fn check(run: &Run, ship: ShipId, round: Round, reason: EndReason, outcome: Option<&Outcome>) {
    let transcript = &run.transcripts[usize::from(ship.0)];
    let game_overs = transcript
        .iter()
        .filter(|message| matches!(message, AdmiraltyToShip::GameOver { .. }))
        .count();
    if game_overs != 1 {
        fail(
            run,
            ship,
            "exactly one GameOver",
            format!("{game_overs} GameOver messages"),
        );
    }
    match transcript.last() {
        Some(AdmiraltyToShip::GameOver {
            round: r,
            reason: why,
            outcome: told,
        }) if *r == round && *why == reason && told.as_ref() == outcome => {}
        other => fail(
            run,
            ship,
            &format!("GameOver {{ round: {round}, reason: {reason:?}, outcome: {outcome:?} }} last"),
            other,
        ),
    }
    let result_for_last_round = transcript
        .iter()
        .any(|message| matches!(message, AdmiraltyToShip::RoundResult { round: r, .. } if *r == round));
    if reason != EndReason::RoundCap && result_for_last_round {
        fail(
            run,
            ship,
            &format!("no RoundResult for round {round}, which ended its game"),
            "one",
        );
    }
}
