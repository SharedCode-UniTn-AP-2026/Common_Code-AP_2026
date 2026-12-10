use super::helpers::{assert_views_consistent, generate_with, hold_rounds};
use crate::Chart;
use clues::Clue;
use geometry::Cell;
use messages::messages::info_types::Outcome;
use shared::{Params, ShipId};
use std::collections::BTreeSet;
use views::ShipStatus;

/// Ship used as the learner in the scenarios below.
const LEARNER: ShipId = ShipId(2);

/// Verifies [`Chart::learn`]: clues are stored, never forgotten, and never earn ranking credit.
///
/// # Panics
///
/// Panics if `learn` fails to record clues, shrinks existing clues, panics on an unknown
/// [`ShipId`], or awards `full_clues` ranking credit for unissued clues.
pub fn learn<C: Chart>() {
    ignores_unknown_ship::<C>();
    records_clues::<C>();
    never_forgets_clues::<C>();
    does_not_count_as_full_clues::<C>();
}

/// A clue that holds for every cell inside `radius`.
fn universal_true_clue(radius: u32) -> Clue {
    Clue::Within {
        centre: Cell { q: 0, r: 0 },
        radius: radius.saturating_add(1),
    }
}

/// Generates a chart together with a clue that is true on it.
fn chart_and_clue<C: Chart>(params: &Params) -> (C, Clue) {
    let (_, chart) = generate_with::<C>(params);
    (chart, universal_true_clue(params.archipelago_radius))
}

/// Clues currently held by `ship`; panics if it is sunk.
fn owned_clues<C: Chart>(chart: &C, ship: ShipId) -> BTreeSet<Clue> {
    match chart.view_for(ship).expect("ship afloat").ship_status {
        ShipStatus::Afloat { owned_clues, .. } => owned_clues,
        ShipStatus::Sunk { .. } => panic!("ship must be afloat"),
    }
}

/// Panics if learning for a [`ShipId`] outside the roster panics or breaks the views.
fn ignores_unknown_ship<C: Chart>() {
    let (mut chart, clue) = chart_and_clue::<C>(&Params::default());
    chart.learn(ShipId(99), &[clue]);
    assert_views_consistent(&chart);
}

/// Panics unless a learned clue shows up among the ship's clues.
fn records_clues<C: Chart>() {
    let (mut chart, clue) = chart_and_clue::<C>(&Params::default());
    chart.learn(LEARNER, &[clue]);
    assert!(owned_clues(&chart, LEARNER).contains(&clue));
}

/// Panics if learning a second clue drops the first one.
fn never_forgets_clues<C: Chart>() {
    let params = Params::default();
    let (mut chart, first) = chart_and_clue::<C>(&params);
    let second = universal_true_clue(params.archipelago_radius.saturating_add(5));

    chart.learn(LEARNER, &[first]);
    let before = owned_clues(&chart, LEARNER);
    chart.learn(LEARNER, &[second]);
    let after = owned_clues(&chart, LEARNER);

    assert!(before.is_subset(&after));
    assert!(after.contains(&second));
}

/// Panics if clues added through `learn` count as `full_clues` in the final ranking.
fn does_not_count_as_full_clues<C: Chart>() {
    let cap = 3;
    let (mut chart, clue) = chart_and_clue::<C>(&Params::default().with_round_cap(cap));
    chart.learn(LEARNER, &[clue]);
    hold_rounds(&mut chart, cap);

    let Some(Outcome::RoundCap { ranking }) = chart.outcome() else {
        panic!("expected Outcome::RoundCap after round_cap");
    };
    for standing in ranking {
        assert_eq!(
            standing.full_clues, 0,
            "unissued clues added via learn must not count as full_clues"
        );
    }
}
