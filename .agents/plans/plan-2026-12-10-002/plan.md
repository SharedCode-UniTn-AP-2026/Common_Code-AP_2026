# Plan: Clean up the `Chart` conformance suite

## Goal

Restructure `src/conformance/src/chart/conformance` so that:

1. a helper used by one test lives in that test's file; only helpers used by two or more files stay in `helpers.rs`;
2. there is one test module and one public entry point per `Chart` method (`generate`, `params`, `map`,
   `weather_seed`, `round`, `outcome`, `is_sunken`, `view_for`, `spectator_view`, `validate`, `apply`,
   `advance_round`, `learn`);
3. every function is small and checks one behaviour.

## Steps

1. Keep in `helpers.rs` only what is shared: `ALL_SHIPS`, `generate_with`, `sample_params`, `hold_all`,
   `hold_round`, `ChartSnapshot`, the view-equality helpers, `assert_charts_match`,
   `assert_views_consistent`, `assert_reports_no_leak`.
2. Move single-use helpers next to their test: map invariants -> `map.rs`, `universal_true_clue` -> `learn.rs`.
3. Replace the multi-method tests with one file per method; each public entry point only calls small private
   scenario functions. `determinism` is split into `generate` and `advance_round` scenarios.
4. Deduplicate the five copy-pasted `generr_*` bodies in `generate.rs` behind one table-driven checker.
5. Export every module from `mod.rs`; `all` was never exported (dead code warning), fix that.
6. Validate: `cargo fmt --check`, `cargo clippy` (pedantic is denied by the crate), `cargo doc`.
