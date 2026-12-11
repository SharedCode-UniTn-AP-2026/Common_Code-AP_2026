use super::helpers::{ALL_SHIPS, generate_with};
use crate::Chart;
use shared::Params;

/// Checks [`Chart::is_sunken`] on a fresh chart against **Main 5.2**.
///
/// Passing guarantees that no ship of a freshly generated chart is reported sunk.
///
/// # Panics
///
/// Panics if a ship starts sunk, or if generation fails for 100 random seeds.
pub fn is_sunken<C: Chart>() {
    nobody_starts_sunk::<C>();
}

/// **Main 5.2**: every Ship starts afloat.
///
/// Panics if any ship of a fresh chart is reported sunk.
fn nobody_starts_sunk<C: Chart>() {
    let (_, chart) = generate_with::<C>(&Params::default());
    for id in ALL_SHIPS {
        assert!(!chart.is_sunken(id), "ship {id:?} must start afloat");
    }
}
