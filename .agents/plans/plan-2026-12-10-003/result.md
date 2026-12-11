# Result — chart conformance suite refactor

One section per step. The author commits each step; the agent does not commit.

## Brainstorm (before step 0)

The concept was refined with the author and reviewed by seven Goldfish reviewers (design, codebase-details, zoom-out, comprehension, implementation-readiness, structural, inventive-catalyst). The resulting brief is the first part of `plan.md`.

Questions and answers:

- *What bothers you most about the tests?* — What the tests actually prove, duplicated tests, weak tests.
- *Where is the spec?* — Main and Protocol PDFs (`proj/main.pdf`, `proj/protocol.pdf`), read as text.
- *How can reproducibility be tested with randomness?* — Seed the randomness and report the seed; options were a fixed seed range, a master seed with override, or proptest.
- *In proptest, how many seeds are tested?* — 256 cases by default, the same 256 every run with a deterministic RNG; runtime would need per-property case counts.
- *Decision:* random seeds every run, with the seed shown on failure.
- *Every-seed / some-seed rule and CI seed?* — Adopted; a random seed every run, CI included.
- *Generator, derivation, replay?* — First answer: seed as a parameter, not an env var. Then: no seed parameter at all, `rand::rng().random()`, print seed and `Params` on failure; no derivation. Confirmed.
- *Verification target?* — A bug-injecting test Chart is preferred but some teams objected; none for now, a concrete Chart may come later.
- *Where do cross-method properties live?* — One-owner rule.
- *Unknown `ShipId` tests?* — Agreed: drop unknown-`ship`-argument tests, add "validate rejects out-of-roster ids inside actions"; the Working Group has no more meetings, so `learn` with an unknown `to` is dropped and documented as unspecified.
- *Cross-process determinism?* — Out of scope.
- *`does_not_replay_generation_stream`?* — Rewrite as a labelled heuristic.
- *Plan files?* — One `plan.md` and one `result.md` for the whole refactor; the brief goes at the start of `plan.md`.

## Step 0 — shared helpers

### Changes

- `helpers.rs`
  - New `generate_reported::<C>(seed, params)`: writes `[conformance] <type>::generate(seed = …, params = …)` to stderr, then calls `C::generate`. libtest shows captured stderr only for failing tests.
  - `generate_with` now tries up to 100 fresh random seeds through `generate_reported` (was 10,000 consecutive seeds, unreported). Its panic message states the number of seeds tried.
  - New `Observed`: captures round, weather seed, outcome, params, map radius, corners, terrain of every cell, `water_cells` and `clear_cells` order, spectator view, every `view_for` and `is_sunken`. `assert_same(other, context)` names the first field that differs. Terrain and cell orders use `assert!` so a failure does not print 469 cells.
  - Removed `assert_charts_match`, `ChartSnapshot`, `ship_views_eq`, `spectator_views_eq`.
- `generate.rs`, `advance_round.rs`: determinism tests use `Observed` (now also compare map and params); second generation and `check_step` go through `generate_reported`.
- `weather_seed.rs`: the second generation goes through `generate_reported`.
- `is_sunken.rs`, `view_for.rs`, `validate.rs`: purity checks use `Observed` (they are removed in step 5).
- `spectator_view.rs`: compares embedded views with `assert_eq!` through `ShipView`'s own `PartialEq`.

### Deviation from the brief

The brief planned a drop guard that prints the seed only when a test panics. Implemented instead: print before every generation and rely on libtest capturing stderr. No guard type, no call-site changes, and a panic *inside* `C::generate` is also covered. Cost: with `--nocapture` every generation prints a line, and on failure the relevant seed is the last `[conformance]` line before the panic rather than the only one.

### Bugs the changed tests now catch

- A Chart whose map terrain or `water_cells` order depends on `HashMap` iteration: `generate::is_deterministic` now fails with "map terrain differs" / "water_cells order differs" (before, it passed).
- A Chart that ignores `params` it was given in one of two same-seed generations: "params differ".

### Validation

- `cargo fmt -p ap-2026-common-code-conformance`: clean.
- `cargo clippy -p ap-2026-common-code-conformance --all-targets -- -W clippy::pedantic`: no warnings.
- No `Chart` implementation exists, so no test was run (decision 8).

## Step 1 — `generate`

### Changes (`generate.rs`)

- `check_step` takes `&[Params]` and asserts the exact `GenError` for each; the `fails: false` cases were dropped. New `error_for` helper generates once with a reported random seed.
- `fails_with_vision_range_too_high`: refused cases via `check_step`; the accepted case (radius 2, vision 1) is a separate `assert_ne!`, valid for every seed because step 2 is a parameter check.
- `fails_to_place_islands`: `(1, 1)`, `(2, 2)`.
- `fails_to_place_cliffs`: `(1, 1)`, `(2, 2)` with no islands (was `(2, 1 island, 1 cliff)`, which depends on the island being placed first).
- `fails_to_place_rocks`: `(1, 1)`, `(2, 2)` with no islands or cliffs (same reason).
- `never_fails_with_disconnected_water` → `open_sea_is_connected`: one generation with no islands, cliffs or rocks must not return `WaterNotConnected` (was 100 generations with default params).
- `fails_to_place_treasure`: only the radius-1 case.
- `succeeds_with_default_params` removed: `is_deterministic` calls `generate_with` on the default `Params`.
- Every test's doc cites Main §2.3 (step) or §10.1; the public `generate` doc states what passing guarantees.

### Bugs the tests catch

- A Chart that checks `vision > radius` the wrong way round, or not at all: `fails_with_vision_range_too_high`.
- A Chart that places islands, cliffs or rocks on or next to corners, so it never runs out of room: the matching `fails_to_place_*`.
- A Chart that returns `CantPlace { Island }` for a cliff failure (wrong `GenErrItem`): `fails_to_place_cliffs`.
- A connectivity check that rejects every sea (e.g. it counts land cells, or starts from a cell that is not water): `open_sea_is_connected`.
- A Chart that skips the solvability check: `fails_when_unsolvable`.
- A Chart whose map depends on `HashMap` order: `is_deterministic`.

### Validation

- `cargo fmt`: clean. `cargo clippy -p ap-2026-common-code-conformance --all-targets -- -W clippy::pedantic`: no warnings.
- No test run (no `Chart` available).
- Runtime: about 100 fewer generations at radius 12.

### Follow-up in the same step

- *Citation format?* — Author: write `**Main 2.3**`, not `Main §2.3`. Applied to `generate.rs` and to the `MAX_ATTEMPTS` doc in `helpers.rs`; recorded as decision 15.

## Step 2 — `params`, `map`, `weather_seed`

### Changes

- `params.rs`: test unchanged; doc cites **Main 10.2** and **Protocol 2.6** and states the guarantee.
- `map.rs`:
  - Removed `water_iteration_is_deterministic` (one map iterated twice cannot differ). The order is checked across two same-seed charts in `generate::is_deterministic`.
  - `clear_water_is_connected`: removed the silent `return` on an empty clear set (corners are always clear water).
  - `corners_lie_on_the_rim_in_order`: removed the `if radius > 0` guard (generation refuses `radius <= vision_range`).
  - Every check now cites its section; the public doc lists what passing guarantees instead of "the Main/Protocol documents".
- `weather_seed.rs`:
  - `differs_from_generation_seed` kept for all sample `Params`.
  - `does_not_replay_generation_stream` → `does_not_rebuild_the_world`: one chart with the default `Params`; if `generate(weather_seed)` succeeds, its terrain (every cell) must differ. Dropped the `same_weather` conjunct; the early return on a failed generation is commented. Documented as a heuristic (**Main 2.5**).

### Bugs the tests catch

- A Chart that exposes the input seed as the weather seed: `differs_from_generation_seed`.
- A Chart that exposes the seed it was accepted with after retries (e.g. `seed + 3`) as the weather seed: `does_not_rebuild_the_world` (before, it also needed the weather seeds to match, and compared only `water_cells`, which ignores rock vs clear).
- A Chart whose clear water is empty or split: `clear_water_is_connected` (before, an empty set passed silently).
- A Chart that numbers corners clockwise or starts from the wrong direction: `corners_lie_on_the_rim_in_order`.

### Validation

- `cargo fmt`: clean. `cargo clippy -p ap-2026-common-code-conformance --all-targets -- -W clippy::pedantic`: no warnings.
- No test run (no `Chart` available).

## Step 3 — `round`, `outcome`, `apply`

### Changes

- `round.rs`: removed `starts_at_one` (the first loop iteration of `advances_by_one_per_round` asserts round 1); each assertion now names the round; cites **Main 6.1**, **Protocol 7**.
- `outcome.rs`:
  - Removed `is_none_at_start` (covered by the first iteration of `is_none_until_round_cap`).
  - `is_none_until_round_cap` and `ranks_tied_ships_by_id` (was `is_round_cap_with_tied_ranking`) now share one chart: three generations become one.
  - The reviewers' "short ranking" concern does not apply: `ranking` is `[ShipStanding; 6]`.
  - Cites **Main 6.6** ("ties broken by identifier") and **Protocol 8** ("ascending ShipId").
- `apply.rs`:
  - `holding_does_not_advance_the_round`: dropped the `outcome` assertion (it cannot fail without `advance_round`).
  - `wrong_declare_does_not_end_the_game`: plays the full round (ship 0 declares, the others hold) and checks `outcome()` both after the actions and after `advance_round`. Before, it checked only after `apply`, where a Chart detecting the end in `advance_round` (**Protocol 8.2**) always has no outcome yet.
  - Ownership clarified in `plan.md`: `apply` returns nothing, so a property stays in `apply` when the applied action is its subject.

### Bugs the tests catch

- A Chart that starts at round 0, or advances by more than one: `advances_by_one_per_round`.
- A Chart that ends the game one round early (off-by-one on `round_cap`): `is_none_until_round_cap`.
- A Chart that ranks ties by descending id, or counts clues it never issued: `ranks_tied_ships_by_id`.
- A Chart whose `apply` advances the round: `holding_does_not_advance_the_round`.
- A Chart that ends the game on any `Declare` in `advance_round`: `wrong_declare_does_not_end_the_game` (before, it passed).

### Validation

- `cargo fmt`: clean. `cargo clippy -p ap-2026-common-code-conformance --all-targets -- -W clippy::pedantic`: no warnings.
- No test run (no `Chart` available).

## Step 4 — `advance_round`

### Changes

- `advance_round.rs`:
  - `reports_respect_visibility` + `keeps_views_consistent` → `reports_and_views_stay_consistent`: one chart, both checks after each of 5 hold rounds (two generations become one). Doc states the hold-only limitation.
  - `broadcasts_wrong_declare`: unchanged logic; cites **Main 6.6**.
  - `is_deterministic`: `assert_eq!(reports_a, reports_b)` replaces the length/recipient/event comparison; cites **Main 10.1**.
  - `assert_reports_no_leak` and its three private helpers moved here from `helpers.rs` (single user). The `_ => {}` arm is replaced by an explicit `StruckRock | Sunk` arm with the reason they are unchecked; `Event` is not `#[non_exhaustive]`, so a new variant now fails to compile instead of being skipped. `assert_single_recipient` keeps `<= 1`, now documented (**Main 5.6**).
- `helpers.rs`: `Positions` and `actual_positions` are now `pub` (used by `advance_round.rs` and `assert_views_consistent`); `Event` import removed.

### Bugs the tests catch

- A Chart that sends a private event (e.g. `Moored`) to several ships, or a `Declared` to only some: `reports_and_views_stay_consistent`, `broadcasts_wrong_declare`.
- A Chart whose reports depend on `HashMap` order: `is_deterministic` (now compares whole reports, including any field added to `Report` later).
- Added to `Event` without updating this suite: compile error in `assert_reports_no_leak` (before, silently skipped).

### Known gap found, not fixed

- `assert_fired_recipients` lets an onlooker receive `Fired` only if *its own* cell sees the victim. **Main 5.7** gives allies each other's sight, so a correct Chart that tells an onlooker's ally would fail it. Unreachable today (no scenario fires), so left as is; to fix when firing scenarios are added.

### Validation

- `cargo fmt`: clean. `cargo clippy -p ap-2026-common-code-conformance --all-targets -- -W clippy::pedantic`: no warnings.
- No test run (no `Chart` available).

## Step 5 — `spectator_view`, `view_for`, `is_sunken`, `validate`

### Question and answer

- *Twin-chart purity test or drop purity checks?* — Agent: with only `Hold` and `Declare` scriptable, no later round draws randomness, so the twin test could almost never fail. Author: drop purity tests (decision 16).

### Changes

- `validate.rs`: removed `assert_pure` and `rejects_unknown_ship`; new `rejects_out_of_roster_ids_in_actions` (`Bombard`, `ProposeAlliance`, `AcceptAlliance` naming `ShipId(6)` / `ShipId(255)` must be rejected). Other checks unchanged, now with messages and citations. Public doc notes purity rests on `&self`.
- `view_for.rs`: removed `unknown_ship_has_no_view`; `ships_start_afloat_on_their_corner` → `ships_start_with_initial_state` (no corner assertion; messages on each field); `ships_see_no_rival_in_round_one` checks presence (self only) without restating the corner. Public doc notes purity rests on `&self`.
- `spectator_view.rs`: owns corner placement; citations added.
- `is_sunken.rs`: removed `unknown_ship_leaves_chart_untouched`; keeps `nobody_starts_sunk`.
- `helpers.rs`: `Observed` doc now describes determinism only.

### Bugs the tests catch

- A Chart that panics or accepts `Bombard { target: ShipId(255) }` (e.g. indexes a six-slot array with the id): `rejects_out_of_roster_ids_in_actions` (new).
- A Chart that starts ships with a damaged hull, moored, allied or holding a clue: `ships_start_with_initial_state`.
- A Chart whose round-1 view reveals a rival or omits the ship itself: `ships_see_no_rival_in_round_one`.
- A Chart that places ship `i` on the wrong corner: `shows_every_ship_on_its_corner` (and, through `assert_views_consistent`, `view_for`).

### Not tested any more

- Purity of `validate`, `view_for`, `is_sunken` (decision 16).
- Behaviour for an out-of-roster `ship` argument (decision 10).

### Validation

- `cargo fmt`: clean. `cargo clippy -p ap-2026-common-code-conformance --all-targets -- -W clippy::pedantic`: no warnings.
- No test run (no `Chart` available).

## Step 6 — `learn`

### Changes (`learn.rs`, `helpers.rs`)

- Removed `ignores_unknown_ship` (decision 10); the public doc says learning for an out-of-roster ship is unspecified and not tested.
- `records_clues` + `never_forgets_clues` → `records_and_keeps_clues`: one chart; checks the first clue after learning it, then both after learning a second (**Main 3.2**, **Main 10.5**).
- `does_not_count_as_full_clues` → `learned_clues_do_not_change_ranking`: two charts from one seed, only one is taught a clue, both play 3 hold rounds; the outcomes must be present and equal (**Main 10.5** Ranking).
- Removed the `chart_and_clue` helper; `universal_true_clue` documents why a Chart never issues it (**Main 4.1**).
- `hold_rounds` moved from `helpers.rs` into `learn.rs` (single user).

### Bugs the tests catch

- A Chart whose `learn` replaces the clue set instead of adding to it: `records_and_keeps_clues`.
- A Chart that credits learned clues in the ranking, or reorders the ranking because of them (e.g. ranks by total clues held): `learned_clues_do_not_change_ranking` (before, a reordering with all counts at zero passed).

### Validation

- `cargo fmt`: clean. `cargo clippy -p ap-2026-common-code-conformance --all-targets -- -W clippy::pedantic`: no warnings.
- No test run (no `Chart` available).

## Step 7 — `all`

### Changes

- `all.rs`: run order is now `generate`, `params`, `map`, `weather_seed`, `is_sunken`, `spectator_view`, `view_for`, `validate`, `apply`, `round`, `outcome`, `advance_round`, `learn`, so each module runs after the methods its checks rely on. The doc says what passing guarantees, shows a `#[test]` call (an `ignore` doctest, since no `Chart` exists here), and explains how to read the `[conformance]` seed lines on failure.
- `conformance/mod.rs`: module doc records the conventions for future checks: one owner, every seed, citation format.

### Bugs the order catches earlier

- A Chart whose spectator view puts ships on the wrong corners now fails in `spectator_view`, before `view_for` compares against it.
- A Chart that rejects `Hold` now fails in `validate` (`accepts_hold`), before `round` or `outcome` panic inside a helper with "Hold is valid".

### Validation

- `cargo fmt`: clean. `cargo clippy -p ap-2026-common-code-conformance --all-targets -- -W clippy::pedantic`: no warnings. `cargo test -p ap-2026-common-code-conformance --doc`: 1 ignored.
- No conformance test run (no `Chart` available).

## Summary of the refactor

- **Seeds:** every generation prints its seed and `Params` to stderr; shown only for failing tests. `generate_with` tries at most 100 random seeds.
- **Removed as vacuous or duplicated:** `map::water_iteration_is_deterministic`, `round::starts_at_one`, `outcome::is_none_at_start`, `generate::succeeds_with_default_params`, the purity checks (`validate`, `view_for`, `is_sunken`), the unknown-`ship` tests (`view_for`, `is_sunken`, `validate`, `learn`), corner placement outside `spectator_view`.
- **Rewritten to prove the stated property:** `generate::is_deterministic` and `advance_round::is_deterministic` (map included, whole reports), error cases in `generate` (fail for every seed), `open_sea_is_connected`, `weather_seed::does_not_rebuild_the_world`, `apply::wrong_declare_does_not_end_the_game` (checked after the round closes), `learn::learned_clues_do_not_change_ranking`.
- **Added:** `validate::rejects_out_of_roster_ids_in_actions`.
- **Helpers:** `Observed` replaces four comparison helpers; single-user helpers moved into their module (`assert_reports_no_leak`, `hold_rounds`).
- **Known gaps (out of scope):** no `Chart` to run the suite against; `assert_fired_recipients` ignores ally sight (**Main 5.7**); footprint size (**Main 10.2**); cross-process determinism (**Main 10.1**); scenarios with movement, firing, mooring, rocks or alliances.
