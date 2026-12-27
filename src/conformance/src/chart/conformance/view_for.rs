use super::helpers::{ALL_SHIPS, assert_views_consistent, generate_with};
use crate::Chart;
use shared::{Params, ShipId};
use views::ShipStatus;

/// Checks [`Chart::view_for`] on a fresh chart against **Main 5.1**, **Main 5.2** and **Main 6.2**.
///
/// Passing guarantees that a ship outside the roster has no view; that, whatever the hull strength,
/// every ship starts afloat with a full hull, not moored, without an ally
/// and without clues; that in round 1 each ship sees itself and no rival; and that every view
/// agrees with the spectator view and shows only what its ship can see.
///
/// Purity (**Protocol 8.2**: "`view_for` is pure") is guaranteed by the `&self` signature unless
/// the implementation uses interior mutability, which this suite does not test.
///
/// # Panics
///
/// Panics on the first of those properties that does not hold, or if generation fails for 100
/// random seeds.
pub fn view_for<C: Chart>() {
    let params = Params::default();
    let (_, chart) = generate_with::<C>(&params);

    assert_eq!(chart.view_for(ShipId(6)), None, "ShipId(6) does not exist");
    ships_start_with_initial_state(&chart, &params);
    ships_see_no_rival_in_round_one(&chart);
    assert_views_consistent(&chart);

    let sturdy = params.with_hull_strength(10);
    let (_, chart) = generate_with::<C>(&sturdy);
    ships_start_with_initial_state(&chart, &sturdy);
}

/// **Main 5.2**: every Ship starts afloat, at full hull, holding no Clues, allied to nobody and
/// moored nowhere.
///
/// Panics unless every ship's view shows that state.
fn ships_start_with_initial_state<C: Chart>(chart: &C, params: &Params) {
    for viewer in ALL_SHIPS {
        let view = chart.view_for(viewer).expect("afloat ship must have view");
        let ShipStatus::Afloat {
            hull,
            moored,
            ally,
            owned_clues,
            ..
        } = view.ship_status
        else {
            panic!("ship {viewer:?} must start afloat");
        };

        assert_eq!(hull, params.hull_strength, "{viewer:?} must start at full hull");
        assert!(!moored, "{viewer:?} must start moored nowhere");
        assert_eq!(ally, None, "{viewer:?} must start allied to nobody");
        assert!(owned_clues.is_empty(), "{viewer:?} must start holding no clues");
    }
}

/// **Main 5.1**: no Ship starts in sight of another, for any valid parameters (adjacent corners
/// are `archipelago_radius` apart, and the radius exceeds the vision range).
///
/// Does not rely on `geometry::visible`. Panics if, in round 1, a ship sees a rival or does not
/// see itself.
fn ships_see_no_rival_in_round_one<C: Chart>(chart: &C) {
    for viewer in ALL_SHIPS {
        let view = chart.view_for(viewer).expect("afloat ship must have view");
        for other in ALL_SHIPS {
            let seen = view.ship_position.get(other).is_some();
            assert_eq!(
                seen,
                other == viewer,
                "round 1 view for {viewer:?} wrong about {other:?}"
            );
        }
    }
}
