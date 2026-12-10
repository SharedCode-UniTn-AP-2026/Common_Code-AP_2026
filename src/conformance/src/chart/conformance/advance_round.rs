use super::{ALL_SHIPS, assert_reports_no_leak, assert_views_consistent, generate_with};
use crate::{Chart, Outcome};
use messages::messages::info_types::Action;
use shared::Params;

/// Verifies [`Chart::advance_round`] progression and [`Outcome::RoundCap`] ranking.
///
/// # Panics
///
/// Panics if `round` fails to increment each round, `outcome` triggers early or late,
/// or the final `RoundCap` ranking is invalid.
pub fn advance_round_and_round_cap<C: Chart>() {
    let cap = 5;
    let params = Params::default().with_round_cap(cap);
    let (_seed, mut chart) = generate_with::<C>(&params, 10_000);

    for expected_round in 1..=cap {
        assert_eq!(chart.round(), expected_round);
        assert_eq!(chart.outcome(), None);

        for id in ALL_SHIPS {
            let hold = chart.validate(id, &Action::Hold).expect("Hold is valid");
            chart.apply(hold);
        }
        let reports = chart.advance_round();
        assert_reports_no_leak(&chart, &reports);
        assert_views_consistent(&chart);
    }

    let outcome = chart.outcome().expect("outcome must be Some after round_cap");
    match outcome {
        Outcome::RoundCap { ranking } => {
            assert_eq!(ranking.len(), 6);
            for (idx, standing) in ranking.iter().enumerate() {
                assert_eq!(
                    standing.ship, ALL_SHIPS[idx],
                    "tied 0-clue ranking must break ties by ascending ShipId"
                );
                assert_eq!(standing.full_clues, 0);
                assert_eq!(standing.sunk_round, None);
            }
        }
        other => panic!("expected Outcome::RoundCap, got {other:?}"),
    }
}
