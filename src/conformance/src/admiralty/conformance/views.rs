use super::all::require;
use super::helpers::harness::run;
use super::helpers::stub_chart::StubChart;
use super::helpers::{BROADSIDE, MODES, fail};
use crate::Chart;
use crate::admiralty::Admiralty;
use messages::harness_prelude::{Action, AdmiraltyToShip};
use shared::{Params, ShipId, TurnMode};

const ATTACKER: ShipId = ShipId(0);
const VICTIM: ShipId = ShipId(1);

/// Every `RoundOpen` carries the receiving Ship's own view, as the Chart gives it at that moment
/// (**Protocol 7.2, 13.6**). Ship 0 sinks Ship 1 in round 1, so from round 2 on every other Ship must
/// be shown a sea without Ship 1.
///
/// In round 1 of a Sequential game, a Ship other than these two may be shown the sea before or after
/// the sinking: the order of the Ships is not checked here.
///
/// # Panics
///
/// Panics if `params` is below the suite's minimums, or if the check fails.
pub fn views<A: Admiralty>(params: Params) {
    require(&params);
    let before = StubChart::generate(BROADSIDE.seed, &params).expect("require keeps the radius valid");
    let mut after = StubChart::generate(BROADSIDE.seed, &params).expect("require keeps the radius valid");
    let shot = after
        .validate(ATTACKER, &Action::Bombard { target: VICTIM })
        .expect("the stub accepts a Bombard of an afloat Ship");
    after.apply(shot);

    for mode in MODES {
        let run = run::<A>(&BROADSIDE, params, mode);
        for ship in ShipId::ALL {
            let mut opened = Vec::new();
            for message in &run.transcripts[usize::from(ship.0)] {
                let AdmiraltyToShip::RoundOpen { round, view, .. } = message else {
                    continue;
                };
                opened.push(*round);
                let either = *round == 1 && mode == TurnMode::Sequential && ship != ATTACKER && ship != VICTIM;
                let expected = if *round == 1 { &before } else { &after }.view_for(ship);
                if expected.as_ref() != Some(view) && !(either && after.view_for(ship).as_ref() == Some(view)) {
                    fail(
                        &run,
                        ship,
                        &format!("the Chart's view for this Ship in round {round}, {expected:?}"),
                        view,
                    );
                }
            }
            // Without this, an Admiralty that opens no round would pass with no view checked.
            if ship != VICTIM && opened != (1..=params.round_cap).collect::<Vec<_>>() {
                fail(&run, ship, "a view in every round", opened);
            }
        }
    }
}
