use super::helpers::{ALL_SHIPS, ChartSnapshot, generate_with};
use crate::Chart;
use shared::{Params, ShipId};

/// Verifies [`Chart::is_sunken`]: nobody starts sunk, and unknown ships are handled gracefully.
///
/// # Panics
///
/// Panics if a ship starts sunk, or asking about an unknown ship panics or mutates the chart.
pub fn is_sunken<C: Chart>() {
    nobody_starts_sunk::<C>();
    unknown_ship_leaves_chart_untouched::<C>();
}

/// Panics if any ship of a fresh chart is reported sunk.
fn nobody_starts_sunk<C: Chart>() {
    let (_, chart) = generate_with::<C>(&Params::default(), 10_000);
    for id in ALL_SHIPS {
        assert!(!chart.is_sunken(id), "ship {id:?} must start afloat");
    }
}

/// Panics if asking about a [`ShipId`] outside the roster panics or changes any observable state.
fn unknown_ship_leaves_chart_untouched<C: Chart>() {
    let (_, chart) = generate_with::<C>(&Params::default(), 10_000);
    let snapshot = ChartSnapshot::capture(&chart);

    let _ = chart.is_sunken(ShipId(6));
    let _ = chart.is_sunken(ShipId(255));

    snapshot.assert_unchanged(&chart);
}
