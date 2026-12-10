use super::helpers::{generate_with, sample_params};
use crate::Chart;

/// Verifies that [`Chart::params`] returns exactly the [`Params`](shared::Params) given to [`Chart::generate`].
///
/// # Panics
///
/// Panics if the returned parameters differ from the ones used for generation.
pub fn params<C: Chart>() {
    for params in sample_params() {
        let (_, chart) = generate_with::<C>(&params, 10_000);
        assert_eq!(chart.params(), params, "Params should be the same through generate");
    }
}
