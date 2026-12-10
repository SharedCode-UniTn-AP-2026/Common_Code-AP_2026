use super::helpers::{ALL_SHIPS, assert_charts_match, generate_with};
use crate::Chart;
use messages::messages::info_types::Action;
use shared::Params;

/// Verifies deterministic generation and deterministic replay across identical action sequences.
///
/// # Panics
///
/// Panics if generating twice with the same `(seed, params)` or replaying the same
/// sequence of actions produces divergent state or reports.
pub fn determinism<C: Chart>() {
    let params = Params::default().with_round_cap(6);
    let (seed, mut chart_a) = generate_with::<C>(&params, 10_000);
    let mut chart_b = C::generate(seed, &params).expect("same seed must succeed deterministically");

    assert_charts_match(&chart_a, &chart_b);

    for round in 1..=3 {
        assert_eq!(chart_a.round(), round);
        for (idx, &id) in ALL_SHIPS.iter().enumerate() {
            let action = if idx == usize::try_from(round).unwrap_or(0) {
                Action::Declare
            } else {
                Action::Hold
            };
            let va = chart_a.validate(id, &action).expect("valid action");
            let vb = chart_b.validate(id, &action).expect("valid action");
            chart_a.apply(va);
            chart_b.apply(vb);
        }
        let ra = chart_a.advance_round();
        let rb = chart_b.advance_round();
        assert_eq!(ra.len(), rb.len(), "report count mismatch in round {round}");
        for (pa, pb) in ra.iter().zip(rb.iter()) {
            assert_eq!(pa.to, pb.to, "report recipients mismatch in round {round}");
            assert_eq!(pa.event, pb.event, "report event mismatch in round {round}");
        }
        assert_charts_match(&chart_a, &chart_b);
    }
}
