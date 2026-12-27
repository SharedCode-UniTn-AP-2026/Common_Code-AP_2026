use super::{chart_use, determinism, game_over, mail, rejections, rounds, views, welcome};
use crate::admiralty::Admiralty;
use shared::Params;

/// Smallest round cap a check can pass with: a declaration in round 2, a round after a sinking,
/// and a round-1 token to replay in round 2.
const MIN_ROUND_CAP: u32 = 3;
/// Smallest deadline, so an on-time Ship's thread is scheduled before it expires. Not measured.
const MIN_DEADLINE_MS: u32 = 50;
/// The six corners must be distinct cells.
const MIN_RADIUS: u32 = 1;
/// Keeps the stub's all-water map small.
const MAX_RADIUS: u32 = 64;

/// The suite's default [`Params`]: [`Params::default`] with a round cap of 5 and a 200 ms deadline,
/// so a scenario with a Ship that never answers waits about one second.
#[must_use]
pub fn default_params() -> Params {
    Params::default().with_round_cap(5).with_round_deadline_ms(200)
}

/// Refuses `Params` under which a check could not pass.
///
/// # Panics
///
/// Panics, naming the field, if the round cap is below 3, the deadline below 50 ms, or the
/// archipelago radius outside 1 to 64.
pub(crate) fn require(params: &Params) {
    assert!(
        params.round_cap >= MIN_ROUND_CAP,
        "admiralty conformance: round_cap must be at least {MIN_ROUND_CAP}, got {}",
        params.round_cap
    );
    assert!(
        params.round_deadline_ms >= MIN_DEADLINE_MS,
        "admiralty conformance: round_deadline_ms must be at least {MIN_DEADLINE_MS}, got {}",
        params.round_deadline_ms
    );
    assert!(
        (MIN_RADIUS..=MAX_RADIUS).contains(&params.archipelago_radius),
        "admiralty conformance: archipelago_radius must be within {MIN_RADIUS}..={MAX_RADIUS}, got {}",
        params.archipelago_radius
    );
}

/// Runs the whole Admiralty suite with [`default_params`].
///
/// ```ignore
/// #[test]
/// fn admiralty_conforms() {
///     conformance::admiralty::all::<MyAdmiralty>();
/// }
/// ```
///
/// # Panics
///
/// Panics at the first failing check; see [`all_with`].
pub fn all<A: Admiralty>() {
    all_with::<A>(default_params());
}

/// Runs the whole Admiralty suite with `params`, from basic checks to composite ones.
///
/// Start from [`default_params`] and change what you need, for example
/// `default_params().with_round_deadline_ms(1000)` on a slow machine.
///
/// # Panics
///
/// Panics if `params` is below the suite's minimums (round cap 3, deadline 50 ms, radius 1 to 64),
/// or at the first failing check, with a message naming the game and what was expected.
pub fn all_with<A: Admiralty>(params: Params) {
    welcome::<A>(params);
    rounds::<A>(params);
    views::<A>(params);
    rejections::<A>(params);
    mail::<A>(params);
    game_over::<A>(params);
    chart_use::<A>(params);
    determinism::<A>(params);
}
