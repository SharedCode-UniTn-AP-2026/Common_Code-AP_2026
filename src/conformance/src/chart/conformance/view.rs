use super::{ALL_SHIPS, ChartSnapshot, assert_views_consistent, generate_with};
use crate::Chart;
use geometry::Map;
use shared::{Params, ShipId};
use views::ShipStatus;

/// Verifies [`Chart::view_for`] and [`Chart::spectator_view`] purity, filtering, and bounds.
///
/// # Panics
///
/// Panics if views leak out-of-sight ships, disagree with `spectator_view`, mutate state,
/// or fail on out-of-roster [`ShipId`] values.
pub fn views<C: Chart>() {
    let params = Params::default();
    let (_seed, chart) = generate_with::<C>(&params, 10_000);

    let snap = ChartSnapshot::capture(&chart);
    assert!(chart.view_for(ShipId(6)).is_none());
    assert!(chart.view_for(ShipId(255)).is_none());
    let _ = chart.is_sunken(ShipId(6));
    let _ = chart.is_sunken(ShipId(255));
    snap.assert_unchanged(&chart);

    assert_views_consistent(&chart);

    let corners = chart.map().corners();
    for (idx, &viewer) in ALL_SHIPS.iter().enumerate() {
        let view = chart.view_for(viewer).expect("afloat ship must have view");
        match &view.ship_status {
            ShipStatus::Afloat {
                position,
                hull,
                moored,
                ally,
                owned_clues,
            } => {
                assert_eq!(*position, corners[idx], "ship {viewer:?} must start on corner {idx}");
                assert_eq!(*hull, params.hull_strength);
                assert!(!moored);
                assert_eq!(*ally, None);
                assert!(owned_clues.is_empty());
            }
            ShipStatus::Sunk { .. } => panic!("ship {viewer:?} must start afloat"),
        }

        // Round 1: archipelago_radius > vision_range, so no rival may be visible.
        for &other in &ALL_SHIPS {
            if other == viewer {
                assert_eq!(*view.ship_position.get(other), Some(corners[idx]));
            } else {
                assert_eq!(
                    *view.ship_position.get(other),
                    None,
                    "round 1 view for {viewer:?} leaked {other:?}"
                );
            }
        }
    }
}
