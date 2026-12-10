# Result: Clean up the `Chart` conformance suite

## Changes

- `helpers.rs` now only holds what two or more tests share: `ALL_SHIPS`, `sample_params`, `generate_with`,
  `hold_all`, `hold_round`, `hold_rounds`, `ChartSnapshot`, `ship_views_eq`, `spectator_views_eq`,
  `assert_charts_match`, `assert_views_consistent`, `assert_reports_no_leak`. The last two were split into
  small private functions.
- Single-use helpers moved into the file that uses them: the map invariants into `map.rs`,
  `universal_true_clue` into `learn.rs`.
- One module and one public entry point per `Chart` method: `generate`, `params`, `map`, `weather_seed`,
  `round`, `outcome`, `is_sunken`, `view_for`, `spectator_view`, `validate`, `apply`, `advance_round`, `learn`.
  Each entry point only calls small private scenario functions that check a single behaviour.
- `generate.rs`: the five copy-pasted `generr_*` bodies now share a table-driven `check_step`; `generate_ok`
  reuses `generate_with`.
- Removed `determinism.rs`, `validate_apply.rs`, `view.rs`. Determinism is checked where it belongs:
  `generate::is_deterministic` and `advance_round::is_deterministic`.
- `all` was never exported (dead-code warning); it is now, and calls every per-method test.

### Behaviour differences to be aware of

- Public API: the old names (`generate_invariants`, `determinism`, `views`, `validate_and_unit_actions`,
  `advance_round_and_round_cap`, `learn_and_ranking`, `generr_*`, `generate_ok`) are gone; the `generr_*`
  scenarios are now private to `generate`.
- `params` compares the whole `Params` (the old test skipped `round_deadline_ms`).
- New small checks: `spectator_view` (ships on corners; embedded views equal `view_for`),
  `apply` (Hold does not advance the round), `is_sunken` (unknown ship leaves the chart untouched).

## Validation

- `cargo clippy -p ap-2026-common-code-conformance --all-targets -- -D warnings` (crate denies pedantic): clean.
- `cargo fmt -p ap-2026-common-code-conformance -- --check`: clean.
- `cargo doc`: fails only on four intra-doc links in `chart_trait.rs` and `outcome.rs` (`Ship`, `Clues`),
  which this change does not touch.
- The suite was **not run against a `Chart` implementation**: none exists on this branch.

## Questions and answers

- Q: May I attach the repository with push access? A: No (declined). Read-only was accepted; the work is
  delivered as a `.patch` file the user applies.
