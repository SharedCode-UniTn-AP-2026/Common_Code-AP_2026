use super::{
    advance_round, apply, generate, is_sunken, learn, map, outcome, params, round, spectator_view, validate, view_for,
    weather_seed,
};
use crate::Chart;

/// Runs the full available conformance suite for a [`Chart`] implementation, one test per method.
///
/// # Panics
///
/// Panics if any [`Chart`] conformance test fails.
pub fn all<C: Chart>() {
    generate::<C>();
    params::<C>();
    map::<C>();
    weather_seed::<C>();
    round::<C>();
    outcome::<C>();
    is_sunken::<C>();
    view_for::<C>();
    spectator_view::<C>();
    validate::<C>();
    apply::<C>();
    advance_round::<C>();
    learn::<C>();
}
