use super::{ALL_SHIPS, assert_views_consistent, generate_with, universal_true_clue};
use crate::{Chart, Outcome};
use messages::messages::info_types::Action;
use shared::{Params, ShipId};
use std::collections::BTreeSet;
use views::ShipStatus;

/// Verifies [`Chart::learn`] clue storage, monotonicity, and ranking integrity.
///
/// # Panics
///
/// Panics if `learn` fails to record clues, shrinks existing clues, panics on an unknown
/// [`ShipId`], or awards `full_clues` ranking credit for unissued clues.
pub fn learn_and_ranking<C: Chart>() {
    let cap = 3;
    let params = Params::default().with_round_cap(cap);
    let (_seed, mut chart) = generate_with::<C>(&params, 10_000);

    let target = ShipId(2);
    let clue_a = universal_true_clue(params.archipelago_radius);
    let clue_b = universal_true_clue(params.archipelago_radius.saturating_add(5));

    // Must not panic on invalid ShipId.
    chart.learn(ShipId(99), &[clue_a]);

    chart.learn(target, &[clue_a]);
    let clues_after_first = match chart.view_for(target).expect("ship afloat").ship_status {
        ShipStatus::Afloat { owned_clues, .. } => owned_clues,
        ShipStatus::Sunk { .. } => panic!("ship must be afloat"),
    };
    assert!(clues_after_first.contains(&clue_a));

    chart.learn(target, &[clue_b]);
    let clues_after_second = match chart.view_for(target).expect("ship afloat").ship_status {
        ShipStatus::Afloat { owned_clues, .. } => owned_clues,
        ShipStatus::Sunk { .. } => panic!("ship must be afloat"),
    };
    assert!(clues_after_first.is_subset(&clues_after_second));
    assert!(clues_after_second.contains(&clue_b));

    assert_views_consistent(&chart);

    for _ in 1..=cap {
        for id in ALL_SHIPS {
            let hold = chart.validate(id, &Action::Hold).expect("Hold is valid");
            chart.apply(hold);
        }
        let _ = chart.advance_round();
    }

    match chart.outcome().expect("round cap reached") {
        Outcome::RoundCap { ranking } => {
            let seen: BTreeSet<ShipId> = ranking.iter().map(|s| s.ship).collect();
            assert_eq!(seen.len(), 6);
            for standing in ranking {
                assert_eq!(
                    standing.full_clues, 0,
                    "unissued clues added via learn must not count as full_clues"
                );
            }
        }
        other => panic!("expected Outcome::RoundCap, got {other:?}"),
    }
}
