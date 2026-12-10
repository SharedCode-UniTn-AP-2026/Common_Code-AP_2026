# Plan: Expand `Chart` Conformance Suite Beyond `generate()`

## Goal

Extend `src/conformance` to verify all methods on the `Chart` trait (`params`, `map`, `weather_seed`, `round`, `outcome`, `is_sunken`, `view_for`, `spectator_view`, `validate`, `apply`, `advance_round`, and `learn`), in addition to strengthening `generate()` invariant checks, strictly adhering to the Main document and final Protocol document and keeping all edits inside `src/conformance` (and `.agents`).

## Steps

1. **Resolve crate build and trait imports inside `src/conformance`:**
   - Update `src/conformance/Cargo.toml` so `messages` (and `clues` if required) resolve cleanly in the workspace instead of the stale `messages-channel-lib` git branch.
   - Fix imports in `src/conformance/src/chart/chart_trait.rs` (missing `Clue`, duplicate `Rejection`, unused imports) and verify `cargo check -p ap-2026-common-code-conformance` passes.

2. **Add shared test harness helpers in `src/conformance/src/chart/`:**
   - Helpers to generate deterministic small/medium test charts with retry bounds (`generate_with`), inspect `SpectatorView` / `ShipView` via `KeyedSource`, and compute shortest wind-legal paths using `Map` + `wind_at`.
   - Global invariant verifier checking map geometry, ship occupancy/bounds/hulls, `view_for` anti-leak visibility (`visible` + ally sight), and `Report` visibility rules.

3. **Implement targeted conformance test functions for every `Chart` method:**
   - **Generation & Accessors (`generate_invariants`, `determinism`):** Verify initial `round() == 1`, `outcome() == None`, `is_sunken == false`, `params()` round-trip, `weather_seed()` independence from world generation, corner clear-water invariants, clear-water connectivity, footprint/cliff separation, and deterministic replay.
   - **Views (`views`):** Verify `view_for` purity, `None`/sunk handling, round-1 mutual invisibility, exact `visible()` filtering against `spectator_view()`, and alliance shared-vision addition/removal.
   - **Validation & Application (`validate_and_apply`):**
     - Verify `validate` never mutates state on error or unapplied `Ok`.
     - Hostile/invalid inputs (out-of-bounds, non-neighbour, land, occupied, upwind, not moored, out-of-range, not visible, invalid alliances, sunk/unknown targets) return `Err(Rejection)` without panicking.
     - Movement exclusivity, sequential cell-vacating follow-through, un-mooring on `Move`, rock entry damage (`hull_strength.div_ceil(2)`), no rock damage on `Hold`, and immediate sinking on lethal rock entry (`by: None`, no clue inheritance).
     - Mooring & Island interactions: `Moor`, `AskClue` (`Respond`, `Wait`, `Refused`, `NothingMore`), wait reset on leave, weakening soundness (`same_variant`, implied by full clue), eventual full-strength delivery, and private `Repaired`/`Visitors` reports.
     - Bombardment & sinking: range/LoS checks, damage, moving target miss/rejection, immediate sinking in `apply`, clue inheritance, silent alliance termination, `Fired`/`Hit`/`Missed` report visibility.
     - Alliances: proposal overwrite, non-automatic mutual proposals, `AcceptAlliance`, `BreakAlliance`, global announcements.
     - `Declare`: wrong declaration broadcast without ending game; right declaration (discovered by solving full-strength island clues) triggers `Outcome::Declared`.
   - **Round Advancement, Outcomes & `learn` (`round_and_outcomes`, `learn_and_ranking`):**
     - 60-round wind law verification via `advance_round`.
     - `Outcome::RoundCap` and `Outcome::AllSunk` with ranking sorted by descending `full_clues`, ascending `ShipId`, and preserved `sunk_round` / pre-transfer `full_clues`.
     - `learn` adds clues monotonically, transfers on kill, and does NOT award `full_clues` ranking credit for fabricated true clues or weakened clues.
   - **Randomized Multi-Round Fuzz Simulation (`fuzz_invariants`):**
     - Simulate multi-round games with valid and hostile actions, asserting global state, view, and report invariants after every call.

4. **Export & Document:**
   - Export all new conformance test functions (and a combined top-level `all::<C>()` runner if appropriate) from `src/conformance/src/chart/mod.rs` with full doc comments (including `# Panics` sections) satisfying `#![deny(missing_docs)]`, `#![deny(unsafe_code)]`, and `#![deny(clippy::pedantic)]`.

5. **Validation:**
   - Run `cargo fmt --all -- --check` (or `rustfmt` on `src/conformance`), `cargo clippy -p ap-2026-common-code-conformance --all-targets -- -D warnings -W clippy::pedantic`, `RUSTDOCFLAGS="-D warnings" cargo doc -p ap-2026-common-code-conformance --no-deps`, and `cargo test -p ap-2026-common-code-conformance`.
   - Write `result.md`.
