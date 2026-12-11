use super::helpers::{generate_reported, generate_with, hold_round};
use crate::Chart;
use clues::Clue;
use geometry::Cell;
use shared::{Params, Round, ShipId};
use std::collections::BTreeSet;
use views::ShipStatus;

/// Ship used as the learner in the scenarios below.
const LEARNER: ShipId = ShipId(2);

/// Checks [`Chart::learn`] against **Main 3.2** and **Main 10.5** (Clues, Ranking).
///
/// Passing guarantees that a learned clue is added to the ship's clues and kept when more are
/// learned, and that learning clues the Chart never issued leaves the final ranking exactly as it
/// would have been without them.
///
/// Learning for a ship outside the roster is unspecified and not tested.
///
/// # Panics
///
/// Panics if a learned clue is missing or a held clue is dropped, if learning changes the final
/// outcome, if `Hold` is rejected, or if generation fails for 100 random seeds.
pub fn learn<C: Chart>() {
    records_and_keeps_clues::<C>();
    learned_clues_do_not_change_ranking::<C>();
}

/// A clue that holds for every cell of a sea of radius `radius`.
///
/// It rules out nothing, so a Chart building tight Clues (**Main 4.1**) never issues it: it is
/// always a clue the learner was not issued.
fn universal_true_clue(radius: u32) -> Clue {
    Clue::Within {
        centre: Cell { q: 0, r: 0 },
        radius: radius.saturating_add(1),
    }
}

/// Clues currently held by `ship`.
///
/// # Panics
///
/// Panics if `ship` has no view or is sunk.
fn owned_clues<C: Chart>(chart: &C, ship: ShipId) -> BTreeSet<Clue> {
    match chart.view_for(ship).expect("ship afloat").ship_status {
        ShipStatus::Afloat { owned_clues, .. } => owned_clues,
        ShipStatus::Sunk { .. } => panic!("ship must be afloat"),
    }
}

/// Plays `rounds` rounds where every ship holds.
///
/// # Panics
///
/// Panics if `Hold` is rejected for any ship.
fn hold_rounds<C: Chart>(chart: &mut C, rounds: Round) {
    for _ in 0..rounds {
        hold_round(chart);
    }
}

/// **Main 3.2**: once a Ship has a Clue it has it for the rest of the game; **Main 10.5**: a
/// Ship's Clue set never shrinks.
///
/// Panics unless the learner holds the first clue after learning it, and both clues after
/// learning a second one.
fn records_and_keeps_clues<C: Chart>() {
    let params = Params::default();
    let (_, mut chart) = generate_with::<C>(&params);
    let first = universal_true_clue(params.archipelago_radius);
    let second = universal_true_clue(params.archipelago_radius.saturating_add(5));

    chart.learn(LEARNER, &[first]);
    assert!(owned_clues(&chart, LEARNER).contains(&first), "first clue not recorded");

    chart.learn(LEARNER, &[second]);
    let held = owned_clues(&chart, LEARNER);
    assert!(held.contains(&first), "first clue dropped after learning a second");
    assert!(held.contains(&second), "second clue not recorded");
}

/// **Main 10.5** Ranking: a Ship sent nothing but true Clues it was never issued ranks exactly
/// where it would have without them.
///
/// Two charts from one seed play the same hold rounds up to the cap; only one has the learner
/// sent a clue. Panics unless both end with the same outcome.
fn learned_clues_do_not_change_ranking<C: Chart>() {
    let cap = 3;
    let params = Params::default().with_round_cap(cap);
    let (seed, mut taught) = generate_with::<C>(&params);
    let mut untaught = generate_reported::<C>(seed, &params).expect("same seed must succeed deterministically");

    taught.learn(LEARNER, &[universal_true_clue(params.archipelago_radius)]);
    hold_rounds(&mut taught, cap);
    hold_rounds(&mut untaught, cap);

    assert!(untaught.outcome().is_some(), "game must end at the round cap");
    assert_eq!(
        taught.outcome(),
        untaught.outcome(),
        "learning an unissued clue changed the outcome"
    );
}
