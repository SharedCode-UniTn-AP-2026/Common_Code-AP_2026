use super::helpers::{generate_reported, generate_with, sample_params};
use crate::Chart;
use geometry::{Cell, Map, Terrain};
use shared::{Params, Seed};

/// Checks [`Chart::weather_seed`] against **Main 2.5**: the weather seed is not the seed the
/// Archipelago was generated from.
///
/// Passing guarantees that the weather seed differs from the generation seed, and that generating
/// from the weather seed does not rebuild the same world. Full independence of the two streams
/// cannot be observed from outside (**Main 2.5**), so the second check is a heuristic for one
/// known leak, not a proof.
///
/// # Panics
///
/// Panics if the weather seed equals the generation seed, if generating from the weather seed
/// rebuilds the same terrain, or if generation fails for 100 random seeds.
pub fn weather_seed<C: Chart>() {
    for params in sample_params() {
        let (seed, chart) = generate_with::<C>(&params);
        differs_from_generation_seed(&chart, seed);
    }
    does_not_rebuild_the_world::<C>();
}

/// **Main 2.5**: the weather seed is not the generation seed.
///
/// Panics if they are equal.
fn differs_from_generation_seed<C: Chart>(chart: &C, seed: Seed) {
    assert_ne!(
        chart.weather_seed(),
        seed,
        "weather_seed must differ from generation seed"
    );
}

/// **Main 2.5**: a Ship holding the generation seed could re-run generation and find the Treasure.
///
/// Heuristic: catches a Chart that exposes the seed it was finally accepted with (for example the
/// input seed advanced by the retries of **Main 2.3**) as the weather seed. Uses the default
/// [`Params`], a sea large enough that two unrelated worlds having the same terrain is negligible.
///
/// Panics if generating from the weather seed gives the same terrain on every cell.
fn does_not_rebuild_the_world<C: Chart>() {
    let params = Params::default();
    let (_, chart) = generate_with::<C>(&params);
    // A weather seed that cannot generate a world cannot rebuild this one: nothing to check.
    let Ok(other) = generate_reported::<C>(chart.weather_seed(), &params) else {
        return;
    };
    assert!(
        terrain(chart.map()) != terrain(other.map()),
        "generating from weather_seed rebuilds the same world"
    );
}

/// Terrain of every cell of `map`, in disc order.
fn terrain(map: &impl Map) -> Vec<Option<Terrain>> {
    Cell::disc(Cell { q: 0, r: 0 }, map.radius())
        .map(|cell| map.terrain(cell))
        .collect()
}
