use super::helpers::{ALL_SHIPS, generate_with};
use crate::Chart;
use geometry::Map;
use shared::Params;

/// Checks [`Chart::spectator_view`] on a fresh chart against **Main 5.1**, **Protocol 2.2** and
/// **Protocol 10.1**.
///
/// Passing guarantees that ship `i` is shown on corner `i`, and that the view of each ship embedded
/// in the spectator view equals what `view_for` returns for it.
///
/// # Panics
///
/// Panics if the spectator view misplaces a ship or disagrees with a ship's own view, or if
/// generation fails for 100 random seeds.
pub fn spectator_view<C: Chart>() {
    let (_, chart) = generate_with::<C>(&Params::default());

    shows_every_ship_on_its_corner(&chart);
    embeds_each_ships_own_view(&chart);
}

/// **Main 5.1** and **Protocol 2.2**: Ship `i` starts on corner `i`.
///
/// Panics unless every ship is shown on its starting corner.
fn shows_every_ship_on_its_corner<C: Chart>(chart: &C) {
    let corners = chart.map().corners();
    let view = chart.spectator_view();
    for (idx, &id) in ALL_SHIPS.iter().enumerate() {
        assert_eq!(*view.ship_position.get(id), Some(corners[idx]), "{id:?} misplaced");
    }
}

/// **Protocol 10.1**: the Cartographer receives the complete state, including what each Ship sees.
///
/// Panics unless the per-ship views of the spectator equal `view_for` of the same ships.
fn embeds_each_ships_own_view<C: Chart>(chart: &C) {
    let view = chart.spectator_view();
    for &id in &ALL_SHIPS {
        assert_eq!(view.ship_views.get(id), &chart.view_for(id), "{id:?} view differs");
    }
}
