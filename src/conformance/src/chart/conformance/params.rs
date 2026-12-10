use super::helpers::{generate_with, sample_params};
use crate::Chart;

/// Checks [`Chart::params`] against **Main 10.2** and **Protocol 2.6**: the numeric rules travel in
/// one struct given to the Chart at generation.
///
/// Passing guarantees that, for each sample [`Params`](shared::Params), the chart returns exactly
/// the value it was generated with.
///
/// # Panics
///
/// Panics if the returned parameters differ from the ones used for generation, or if generation
/// fails for 100 random seeds.
pub fn params<C: Chart>() {
    for params in sample_params() {
        let (_, chart) = generate_with::<C>(&params);
        assert_eq!(chart.params(), params, "params must round-trip through generate");
    }
}
