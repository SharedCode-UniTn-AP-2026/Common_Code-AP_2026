use super::helpers::{ALL_SHIPS, Observed, assert_views_consistent, generate_with};
use crate::Chart;
use geometry::Map;
use shared::{Params, ShipId};
use views::ShipStatus;

/// Verifies [`Chart::view_for`]: roster bounds, starting state, round-one blindness and consistency.
///
/// # Panics
///
/// Panics if a view leaks out-of-sight ships, disagrees with the spectator view, mutates state,
/// or fails on out-of-roster [`ShipId`] values.
pub fn view_for<C: Chart>() {
    let params = Params::default();
    let (_, chart) = generate_with::<C>(&params);

    unknown_ship_has_no_view(&chart);
    ships_start_afloat_on_their_corner(&chart, &params);
    ships_see_no_rival_in_round_one(&chart);
    assert_views_consistent(&chart);
}

/// Panics if an unknown [`ShipId`] gets a view, or asking for it changes any observable state.
fn unknown_ship_has_no_view<C: Chart>(chart: &C) {
    let before = Observed::capture(chart);
    assert!(chart.view_for(ShipId(6)).is_none());
    assert!(chart.view_for(ShipId(255)).is_none());
    before.assert_same(&Observed::capture(chart), "view_for on an unknown ship");
}

/// Panics unless every ship starts on its own corner with a full hull, unmoored, unallied and clueless.
fn ships_start_afloat_on_their_corner<C: Chart>(chart: &C, params: &Params) {
    let corners = chart.map().corners();
    for (idx, &viewer) in ALL_SHIPS.iter().enumerate() {
        let view = chart.view_for(viewer).expect("afloat ship must have view");
        let ShipStatus::Afloat {
            position,
            hull,
            moored,
            ally,
            owned_clues,
        } = view.ship_status
        else {
            panic!("ship {viewer:?} must start afloat");
        };

        assert_eq!(position, corners[idx], "ship {viewer:?} must start on corner {idx}");
        assert_eq!(hull, params.hull_strength);
        assert!(!moored);
        assert_eq!(ally, None);
        assert!(owned_clues.is_empty());
    }
}

/// Panics if, in round 1, a ship sees any rival or fails to see itself.
///
/// The archipelago radius exceeds the vision range, so no rival can be visible yet.
fn ships_see_no_rival_in_round_one<C: Chart>(chart: &C) {
    let corners = chart.map().corners();
    for (idx, &viewer) in ALL_SHIPS.iter().enumerate() {
        let view = chart.view_for(viewer).expect("afloat ship must have view");
        for &other in &ALL_SHIPS {
            let expected = (other == viewer).then_some(corners[idx]);
            assert_eq!(
                *view.ship_position.get(other),
                expected,
                "round 1 view for {viewer:?} wrong about {other:?}"
            );
        }
    }
}
