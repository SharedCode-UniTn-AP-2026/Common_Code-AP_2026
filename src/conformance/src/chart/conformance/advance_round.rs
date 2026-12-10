use super::helpers::{
    ALL_SHIPS, Observed, assert_reports_no_leak, assert_views_consistent, generate_reported, generate_with, hold_round,
};
use crate::Chart;
use geometry::Map;
use messages::messages::info_types::Action;
use shared::{Params, ShipId};
use views::{Event, Report};

/// Rounds played by the multi-round scenarios below.
const ROUNDS: u32 = 5;

/// Verifies [`Chart::advance_round`]: report visibility, view consistency, broadcasts and determinism.
///
/// # Panics
///
/// Panics if reports leak to the wrong ships, views become inconsistent, a wrong `Declare`
/// is not broadcast, or replaying the same actions diverges.
pub fn advance_round<C: Chart>() {
    reports_respect_visibility::<C>();
    keeps_views_consistent::<C>();
    broadcasts_wrong_declare::<C>();
    is_deterministic::<C>();
}

/// Generates a chart long enough for [`ROUNDS`] rounds.
fn fresh_chart<C: Chart>() -> C {
    generate_with::<C>(&Params::default().with_round_cap(ROUNDS)).1
}

/// Everyone holds, except `declarer` who declares (wrongly); returns the reports of the round.
fn play_declaring_round<C: Chart>(chart: &mut C, declarer: ShipId) -> Vec<Report> {
    for id in ALL_SHIPS {
        let action = if id == declarer { Action::Declare } else { Action::Hold };
        let valid = chart.validate(id, &action).expect("action is valid");
        chart.apply(valid);
    }
    chart.advance_round()
}

/// Panics if any round's reports reach a ship that must not see them.
fn reports_respect_visibility<C: Chart>() {
    let mut chart = fresh_chart::<C>();
    for _ in 0..ROUNDS {
        let reports = hold_round(&mut chart);
        assert_reports_no_leak(&chart, &reports);
    }
}

/// Panics if views disagree with the real state after any round.
fn keeps_views_consistent<C: Chart>() {
    let mut chart = fresh_chart::<C>();
    for _ in 0..ROUNDS {
        hold_round(&mut chart);
        assert_views_consistent(&chart);
    }
}

/// Panics unless a wrong `Declare` is announced to all six ships.
fn broadcasts_wrong_declare<C: Chart>() {
    let mut chart = fresh_chart::<C>();
    let corner_0 = chart.map().corners()[0];

    let reports = play_declaring_round(&mut chart, ShipId(0));

    let broadcast = reports.iter().any(|r| {
        matches!(r.event, Event::Declared { ship, cell } if ship == ShipId(0) && cell == corner_0)
            && ALL_SHIPS.iter().all(|id| r.to.contains(id))
    });
    assert!(broadcast, "wrong Declare must broadcast Event::Declared to all 6 ships");
}

/// Panics if two charts from the same seed diverge when fed the same actions.
fn is_deterministic<C: Chart>() {
    let params = Params::default().with_round_cap(6);
    let (seed, mut a) = generate_with::<C>(&params);
    let mut b = generate_reported::<C>(seed, &params).expect("same seed must succeed deterministically");

    for (round, &declarer) in (1..=3).zip(&ALL_SHIPS[1..]) {
        let reports_a = play_declaring_round(&mut a, declarer);
        let reports_b = play_declaring_round(&mut b, declarer);
        assert_eq!(
            reports_a.len(),
            reports_b.len(),
            "report count mismatch in round {round}"
        );
        for (ra, rb) in reports_a.iter().zip(&reports_b) {
            assert_eq!(ra.to, rb.to, "report recipients mismatch in round {round}");
            assert_eq!(ra.event, rb.event, "report event mismatch in round {round}");
        }
        Observed::capture(&a).assert_same(&Observed::capture(&b), &format!("same seed, round {round}"));
    }
}
