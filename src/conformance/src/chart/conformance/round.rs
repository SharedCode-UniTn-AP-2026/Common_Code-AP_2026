use super::helpers::{generate_with, hold_round};
use crate::Chart;
use shared::Params;

/// Verifies [`Chart::round`]: it starts at 1 and grows by one per completed round.
///
/// # Panics
///
/// Panics if the initial round is not 1 or it fails to increment after each round.
pub fn round<C: Chart>() {
    starts_at_one::<C>();
    advances_by_one_per_round::<C>();
}

/// Panics unless a freshly generated chart is at round 1.
fn starts_at_one<C: Chart>() {
    let (_, chart) = generate_with::<C>(&Params::default(), 10_000);
    assert_eq!(chart.round(), 1, "initial round must be 1");
}

/// Panics unless each `advance_round` moves `round` up by exactly one.
fn advances_by_one_per_round<C: Chart>() {
    let cap = 5;
    let (_, mut chart) = generate_with::<C>(&Params::default().with_round_cap(cap), 10_000);

    for expected in 1..=cap {
        assert_eq!(chart.round(), expected);
        hold_round(&mut chart);
    }
}
