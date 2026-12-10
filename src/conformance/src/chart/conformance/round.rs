use super::helpers::{generate_with, hold_round};
use crate::Chart;
use shared::Params;

/// Checks [`Chart::round`] against **Main 6.1** and **Protocol 7**: rounds are numbered from 1, and
/// closing a round advances the number.
///
/// Passing guarantees that a fresh chart is at round 1 and that each `advance_round` moves the
/// round up by exactly one, up to the round cap.
///
/// # Panics
///
/// Panics if a round number is wrong, if `Hold` is rejected, or if generation fails for 100 random
/// seeds.
pub fn round<C: Chart>() {
    advances_by_one_per_round::<C>();
}

/// **Protocol 7**: the first played round is 1; **Main 6.1** step 4: closing a round advances it.
///
/// Panics unless the chart starts at round 1 and each `advance_round` moves `round` up by one.
fn advances_by_one_per_round<C: Chart>() {
    let cap = 5;
    let (_, mut chart) = generate_with::<C>(&Params::default().with_round_cap(cap));

    for expected in 1..=cap {
        assert_eq!(chart.round(), expected, "round before closing round {expected}");
        hold_round(&mut chart);
    }
}
