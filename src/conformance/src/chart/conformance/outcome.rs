use super::helpers::{ALL_SHIPS, generate_with, hold_round, hold_rounds};
use crate::Chart;
use messages::messages::info_types::Outcome;
use shared::Params;

/// Round cap used by the scenarios below.
const CAP: u32 = 5;

/// Verifies [`Chart::outcome`]: `None` until the round cap, then a correctly ranked [`Outcome::RoundCap`].
///
/// # Panics
///
/// Panics if an outcome shows up too early, or the final ranking is wrong.
pub fn outcome<C: Chart>() {
    is_none_at_start::<C>();
    is_none_until_round_cap::<C>();
    is_round_cap_with_tied_ranking::<C>();
}

/// Generates a chart that ends after [`CAP`] rounds.
fn capped_chart<C: Chart>() -> C {
    generate_with::<C>(&Params::default().with_round_cap(CAP)).1
}

/// Panics unless a fresh chart has no outcome.
fn is_none_at_start<C: Chart>() {
    assert_eq!(capped_chart::<C>().outcome(), None, "initial outcome must be None");
}

/// Panics if an outcome appears before the last round has been played.
fn is_none_until_round_cap<C: Chart>() {
    let mut chart = capped_chart::<C>();
    for _ in 1..=CAP {
        assert_eq!(chart.outcome(), None);
        hold_round(&mut chart);
    }
}

/// Panics unless, after a scoreless cap, the ranking is `RoundCap` ordered by ascending `ShipId`.
fn is_round_cap_with_tied_ranking<C: Chart>() {
    let mut chart = capped_chart::<C>();
    hold_rounds(&mut chart, CAP);

    let Some(Outcome::RoundCap { ranking }) = chart.outcome() else {
        panic!("expected Outcome::RoundCap after round_cap");
    };
    for (standing, expected) in ranking.iter().zip(ALL_SHIPS) {
        assert_eq!(
            standing.ship, expected,
            "tied 0-clue ranking must break ties by ascending ShipId"
        );
        assert_eq!(standing.full_clues, 0);
        assert_eq!(standing.sunk_round, None);
    }
}
