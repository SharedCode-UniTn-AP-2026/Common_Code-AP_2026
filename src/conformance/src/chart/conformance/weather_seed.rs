use super::helpers::{generate_reported, generate_with, sample_params};
use crate::Chart;
use geometry::Map;
use shared::{Params, Seed};

/// Verifies that [`Chart::weather_seed`] is independent from the generation stream.
///
/// # Panics
///
/// Panics if the weather seed equals the generation seed, or replays the generation RNG stream.
pub fn weather_seed<C: Chart>() {
    for params in sample_params() {
        let (seed, chart) = generate_with::<C>(&params);
        differs_from_generation_seed(&chart, seed);
        does_not_replay_generation_stream(&chart, &params);
    }
}

/// Panics if the weather seed equals the seed used for generation.
fn differs_from_generation_seed<C: Chart>(chart: &C, seed: Seed) {
    assert_ne!(
        chart.weather_seed(),
        seed,
        "weather_seed must differ from generation seed"
    );
}

/// Panics if generating from the weather seed reproduces both the same water and the same weather seed.
fn does_not_replay_generation_stream<C: Chart>(chart: &C, params: &Params) {
    let Ok(other) = generate_reported::<C>(chart.weather_seed(), params) else {
        return;
    };
    let same_water = chart.map().water_cells().eq(other.map().water_cells());
    let same_weather = chart.weather_seed() == other.weather_seed();
    assert!(
        !(same_water && same_weather),
        "weather_seed must not replay the generation RNG stream"
    );
}
