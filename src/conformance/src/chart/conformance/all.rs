use super::{
    advance_round_and_round_cap, determinism, generate, generate_invariants, learn_and_ranking,
    validate_and_unit_actions, views,
};
use crate::Chart;

/// Runs the full available conformance suite for a [`Chart`] implementation.
///
/// # Panics
///
/// Panics if any [`Chart`] conformance test fails.
pub fn all<C: Chart>() {
    generate::<C>();
    generate_invariants::<C>();
    determinism::<C>();
    views::<C>();
    validate_and_unit_actions::<C>();
    advance_round_and_round_cap::<C>();
    learn_and_ranking::<C>();
}
