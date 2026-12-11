use super::{
    advance_round, apply, generate, is_sunken, learn, map, outcome, params, round, spectator_view, validate, view_for,
    weather_seed,
};
use crate::Chart;

/// Runs the whole conformance suite for a [`Chart`] implementation: one check per method.
///
/// Passing guarantees every property listed in the docs of the per-method functions. Call it from a
/// `#[test]` of the crate implementing the [`Chart`]:
///
/// ```ignore
/// #[test]
/// fn conforms() {
///     ap_2026_common_code_conformance::all::<MyChart>();
/// }
/// ```
///
/// Seeds are random on every run. When a check fails, the test output shows one
/// `[conformance] <type>::generate(seed = …, params = …)` line per world generated before the
/// failure; the last one is the world that failed. Rebuild it with `C::generate(seed, &params)`.
///
/// Each module runs after the methods its checks rely on, so the first failure points at the
/// method most likely at fault.
///
/// # Panics
///
/// Panics at the first [`Chart`] conformance check that fails.
pub fn all<C: Chart>() {
    generate::<C>();
    params::<C>();
    map::<C>();
    weather_seed::<C>();
    is_sunken::<C>();
    spectator_view::<C>();
    view_for::<C>();
    validate::<C>();
    apply::<C>();
    round::<C>();
    outcome::<C>();
    advance_round::<C>();
    learn::<C>();
}
