use super::helpers::{ALL_SHIPS, generate_with, hold_round};
use crate::Chart;
use messages::messages::info_types::Outcome;
use shared::Params;

/// Round cap used by the scenario below.
const CAP: u32 = 5;

/// Checks [`Chart::outcome`] against **Main 6.6** and **Protocol 8**.
///
/// Passing guarantees that a game where every ship holds has no outcome until the round cap is
/// played, and then ends in [`Outcome::RoundCap`] with all six ships tied on zero clues, afloat,
/// and ordered by ascending [`ShipId`](shared::ShipId).
///
/// # Panics
///
/// Panics if an outcome shows up before the round cap, if the final outcome or ranking is wrong,
/// if `Hold` is rejected, or if generation fails for 100 random seeds.
pub fn outcome<C: Chart>() {
    let (_, mut chart) = generate_with::<C>(&Params::default().with_round_cap(CAP));
    is_none_until_round_cap(&mut chart);
    ranks_tied_ships_by_id(&chart);
}

/// **Main 6.6**: the game ends when the round limit is reached, not before.
///
/// Plays [`CAP`] rounds where everyone holds. Panics if an outcome appears before the last round
/// has been played.
fn is_none_until_round_cap<C: Chart>(chart: &mut C) {
    for round in 1..=CAP {
        assert_eq!(chart.outcome(), None, "outcome before playing round {round}");
        hold_round(chart);
    }
}

/// **Main 6.6**: with no correct declaration, Ships are ranked by Clues held at full strength,
/// ties broken by identifier; **Protocol 8**: by ascending `ShipId`.
///
/// Expects `chart` to have just played its last round with everyone holding. Panics unless the
/// outcome is [`Outcome::RoundCap`] listing ships `0..6` in order, each with no clue and not sunk.
fn ranks_tied_ships_by_id<C: Chart>(chart: &C) {
    let Some(Outcome::RoundCap { ranking }) = chart.outcome() else {
        panic!("expected Outcome::RoundCap after round_cap");
    };
    for (standing, expected) in ranking.iter().zip(ALL_SHIPS) {
        assert_eq!(
            standing.ship, expected,
            "tied 0-clue ranking must break ties by ascending ShipId"
        );
        assert_eq!(standing.full_clues, 0, "{expected:?} was issued no clue");
        assert_eq!(standing.sunk_round, None, "{expected:?} never sank");
    }
}
