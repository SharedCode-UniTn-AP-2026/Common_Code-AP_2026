use super::helpers::{ALL_SHIPS, generate_with};
use crate::Chart;
use geometry::Map;
use shared::Params;

/// Verifies [`Chart::spectator_view`] on a fresh chart: real positions and every ship's own view.
///
/// # Panics
///
/// Panics if the spectator view misplaces a ship or disagrees with a ship's own view.
pub fn spectator_view<C: Chart>() {
    let (_, chart) = generate_with::<C>(&Params::default());

    shows_every_ship_on_its_corner(&chart);
    embeds_each_ships_own_view(&chart);
}

/// Panics unless every ship is shown on its starting corner.
fn shows_every_ship_on_its_corner<C: Chart>(chart: &C) {
    let corners = chart.map().corners();
    let view = chart.spectator_view();
    for (idx, &id) in ALL_SHIPS.iter().enumerate() {
        assert_eq!(*view.ship_position.get(id), Some(corners[idx]), "{id:?} misplaced");
    }
}

/// Panics unless the per-ship views of the spectator equal `view_for` of the same ships.
fn embeds_each_ships_own_view<C: Chart>(chart: &C) {
    let view = chart.spectator_view();
    for &id in &ALL_SHIPS {
        assert_eq!(view.ship_views.get(id), &chart.view_for(id), "{id:?} view differs");
    }
}
