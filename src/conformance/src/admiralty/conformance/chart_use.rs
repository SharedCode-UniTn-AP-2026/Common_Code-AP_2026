use super::all::require;
use super::helpers::harness::run;
use super::helpers::{CALM, MODES};
use crate::admiralty::Admiralty;
use shared::Params;

/// Each `Chart::apply` comes directly after the `Chart::validate` that produced its action, with no
/// other `apply` in between (**Protocol 7.2, 8.1**). Speculative `validate` calls are allowed
/// (**Protocol 8.2**).
///
/// The stub Chart enforces this in every game the suite plays: its `apply` panics on a stale action,
/// and the harness reports the panic. This check plays one game per mode to name the property. An
/// Admiralty that catches panics around its Chart calls hides the violation from the suite.
///
/// # Panics
///
/// Panics if `params` is below the suite's minimums, or if the check fails.
pub fn chart_use<A: Admiralty>(params: Params) {
    require(&params);
    for mode in MODES {
        run::<A>(&CALM, params, mode);
    }
}
