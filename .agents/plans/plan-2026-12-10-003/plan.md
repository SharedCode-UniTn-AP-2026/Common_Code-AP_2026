# Chart conformance suite refactor

* **Author:** mattiacoll
* **Date:** 2026-12-10

## Overview

The chart conformance suite (`src/conformance/src/chart/conformance/`) is a public library: other groups call `all::<C: Chart>()` (or one of the 13 per-method functions) to check their `Chart` against the Main and Protocol documents. Some of its tests prove less than their names claim, some check the same thing twice, and some can never fail. Its randomness is unseeded from the user's point of view: when a test fails, nobody can tell which seed caused it.

The refactor goes one `Chart` method at a time. Each test must prove one property the spec states, and cite the section. Tests that only restate what the function signature already guarantees, or that compare a value with itself, are removed or rewritten. Seeds stay random on every run, but every failure shows the seed and `Params` needed to rebuild the world. The author reviews and commits each change; the agent never commits.

Paths below are relative to `src/conformance/src/chart/conformance/`. Line numbers come from the Goldfish reviewers.

## Analysis

This section is the Goldfish reviewers' input. Where it differs from **Key Decisions** below (for example the env var and seed derivation in blocker 3), Key Decisions win.

### Facts the reviewers established

- Randomness enters in two places only: `generate_with` (`helpers.rs:44`) and `check_step` (`generate.rs:38`). Neither reports its seed, and most callers discard the returned seed with `let (_, chart)`.
- The public surface is 14 functions (`all` plus 13 per-method), all re-exported through `lib.rs`. Changing their signatures breaks downstream callers.
- No `Chart` implementation exists in this repo, so `cargo test` runs zero conformance tests. A rewritten test can be compiled here but not shown to work.
- `ShipView` and `SpectatorView` already implement `PartialEq` and `Debug` (`src/views/src/views.rs`). The hand-written `ship_views_eq` and `spectator_views_eq` (`helpers.rs:91-114`) repeat that work.
- `Chart` is neither `Clone` nor `Debug`. The only way to get a second identical chart is to generate again from the same seed.

### Blockers (must be settled before per-method work)

1. **The determinism check never compares the world.** `assert_charts_match` and `ChartSnapshot::assert_unchanged` compare the same six fields, and neither looks at `map()` or `params()`. So both `is_deterministic` tests pass even if the same seed yields different terrain, which violates Main §10.1. Fix: merge the two into one `Observed` value (with `PartialEq + Debug`) that also holds the terrain of every cell, the corners, and the order of `water_cells` / `clear_cells`.
2. **Random seeds are fine; seed-dependent assertions are not.** Main §2.3 lets generation give up after a bounded number of attempts. Any test that expects success for an arbitrary seed can therefore fail on a correct Chart. Examples: `never_fails_with_disconnected_water` and the `fails: false` cases of `check_step`. Rule to adopt: a property that must hold for *every* seed is randomised and reports its seed; a property that holds only for *some* seeds is rewritten (for example "with no islands, cliffs or rocks, generation never returns `WaterNotConnected`") or dropped. `check_step`'s `assert_ne!(got, Some(error))` also passes when generation fails for a different reason.
3. **The seed and replay contract is undefined, and every module depends on it.** Reviewer consensus:
   - A master seed comes from `CHART_CONFORMANCE_SEED` if set, otherwise from `rand::rng()`.
   - Each property derives its own seed from the master seed and its name (for example `splitmix64(master ^ fnv1a("generate::is_deterministic"))`). Drawing from one shared generator in call order would shift every later seed whenever a test is added, removed or reordered, which this refactor does in every commit.
   - Use SplitMix64 (a few lines, `Seed` is already `u64`) or a pinned `rand_chacha`. `StdRng` is documented as not portable across `rand` versions.
   - Report through a guard value whose `Drop` checks `std::thread::panicking()` and prints the property, `type_name::<C>()`, master seed, accepted seed, `Params`, and a replay line. The test harness shows stderr only for failing tests. Rejected: a global panic hook (process-wide, races with parallel tests, overwrites the caller's hook) and `catch_unwind` (more code; only needed if `all` should collect every failure).
   - Limitation: nothing prints when the downstream crate builds with `panic = "abort"`.
4. **No target to verify against.** Without a `Chart`, "each test proves its property" cannot be shown. Options: wire in a downstream group's Chart through a `path` dependency, or add a test-only Chart under `src/conformance/tests/` that injects one known bug per property, so every rewritten test is seen failing at least once.

### Major findings

- **Purity checks: replace, do not just delete.** The `&self` argument holds: only interior mutability can break purity, and `ChartSnapshot` reads state back through the same methods, so it misses state that only changes *future* behaviour (for example a `RefCell<Rng>` advanced by `validate`). But Protocol §8.2 ("validate never mutates… may be called speculatively", "view_for is pure") and Main §10.5 ("a rejected action leaves the state untouched") are spec properties; deleting the checks leaves them untested. Replacement: generate charts A and B from the same seed, call `validate`, `view_for`, `spectator_view` and `is_sunken` on A only, then play the same script on both and compare reports and `Observed` every round. One helper covers all three methods. It depends on blocker 1, so it comes after the determinism work. `learn` takes `&mut self`, so a before/after snapshot of every real ship's `owned_clues` is still the right check there.
- **Proptest: not now.** It would have to be a normal dependency (the suite is library code), adding about seven crates to every downstream build. Shrinking a `u64` seed toward 0 yields an unrelated world, not a smaller one. Its failure files would be written next to this crate's sources, and `PROPTEST_CASES` set by a downstream crate would change this suite's runtime. Main §10.5 says "a crate *such as* proptest"; a seeded loop over a property that holds for every seed is already property testing. Proposed instead: a small `check(name, cases, |seed| …)` runner with per-property case counts and a `CHART_CONFORMANCE_CASES` override. Revisit when `Params` or action sequences get generated.
- **Work order: shared infrastructure first.** The seed context changes `generate_with`, which every module calls; doing that inside one method's commit breaks the atomic-commit rule and leaves two seed mechanisms side by side. Step 0 (one to three commits, no change in what is tested): seed derivation and guard, env var, replay entry point, `Observed`, removal of `*_views_eq`. Acceptance: no public signature changes, a forced panic prints the seed, and replaying that seed reproduces the failure. Alternative: add new helpers beside the old ones and migrate one module per commit; under `#![deny]` lints, an unused helper breaks the build, so each old helper must be removed in the same commit as its last user.
- **Where cross-method properties live.** The initial state is asserted in five modules, determinism in two, and view consistency across four. `all` stops at the first panic, so a shared bug is blamed on whichever module runs first. Choose either cross-cutting modules (`determinism.rs`, `initial_state.rs`, `views.rs`) or a strict rule that each property lives in the module of the one method whose return value it asserts.
- **`generate_with` stacks two retry loops.** It tries up to 10,000 consecutive seeds on top of the Chart's own rejection sampling. A broken Chart looks like a hang, and `succeeds_with_default_params` only proves that one seed in 10,000 works. Cap retries (about 100), draw them from the derived seed stream, report the count, and rewrite the success test as "N random seeds each succeed on the first call".
- **Unknown-ship tests lack a clear spec basis.** `view_for.rs:24-29`, `is_sunken.rs:24-32`, `learn.rs:48-52`, `validate.rs:31-35`. Main §10.3 "Hostile input" mentions "references to Ships that do not exist", but it is addressed to the Admiralty. Reviewers split on whether it binds the Chart.
- **Definitions the refactor needs.** "Weak" = (a) already guaranteed by the type system, (b) asserts a proxy instead of the property, (c) has a silent early return, or (d) compares a value with itself. Citation format: `/// Main §10.5 "Views"`; cite Main, add Protocol only where Main is silent, and note it when Protocol contradicts Main. Example: the ascending `ShipId` tie-break (`outcome.rs:38`) is in Protocol §8 only; Main §6.6 just says "by identifier". Failure message template: `[module] property (Main §X): observed …; replay: CHART_CONFORMANCE_SEED=…`.
- **Cross-process determinism (Main §10.1)** cannot be run from inside a library function. Twin charts in one process already catch most `HashMap` ordering bugs, since each `HashMap` gets its own random hasher keys. Either declare it out of scope or add a `fingerprint::<C>(seed, &Params)` function whose stable hash a downstream crate can commit as a golden value.

### Per-test verdicts

| Test | Verdict | Reason |
| --- | --- | --- |
| `generate::fails_with_*`, `fails_to_place_*`, `fails_when_unsolvable` | keep | cite §2.3 steps 2–5, 7, 9 |
| `generate::never_fails_with_disconnected_water` | rewrite | seed-dependent; biggest runtime cost |
| `generate::succeeds_with_default_params` | rewrite | proves 1 in 10,000 seeds |
| `generate::is_deterministic`, `advance_round::is_deterministic` | rewrite | ignore the map |
| `map::water_iteration_is_deterministic` | remove / fold into `Observed` | iterates one map twice, cannot fail |
| other `map::*` | keep | cite §2.3, §5.1 |
| `weather_seed::differs_from_generation_seed` | keep | |
| `weather_seed::does_not_replay_generation_stream` | remove or rewrite as heuristic | Main §2.5 says independence is undetectable from outside; returns silently on error |
| `round::starts_at_one` | remove | covered by first iteration of `advances_by_one_per_round` |
| `outcome::is_none_at_start` | remove | covered by `is_none_until_round_cap` |
| `outcome::is_round_cap_with_tied_ranking` | strengthen | `zip` accepts a short or empty ranking |
| `apply::wrong_declare_does_not_end_the_game` | move | game end is detected in `advance_round` (Protocol §8.2), so the check after `apply` cannot fail |
| corner placement (4 places) | keep once | `spectator_view` owns Main §5.1; `view_for` keeps hull/moored/ally/clues |
| `view_for::ships_see_no_rival_in_round_one` | keep or remove | mostly covered by `assert_views_consistent`; depends on default `Params` |
| `advance_round::reports_respect_visibility`, `keeps_views_consistent` | merge | same 5 hold-only rounds on two charts; nothing moves |
| `learn::ignores_unknown_ship` | rewrite or remove | only checks no panic |
| `learn::does_not_count_as_full_clues` | rewrite | Main §10.5 asks for "ranks exactly where it would have without them": a twin comparison |
| `validate` `assert_pure` wrapper | replace | twin test (see Purity) |
| `helpers::assert_reports_no_leak` | strengthen | `_ => {}` skips `StruckRock`, `Sunk` and new variants |
| `helpers::assert_single_recipient` | strengthen | accepts zero recipients |

## Goals vs. Non-Goals

* **In-Scope Goals:**
  * Each test proves one spec property and cites its section.
  * Remove duplicated and vacuous tests; replace weak ones.
  * Random seeds every run; every failure prints the seed and a replay command; a set seed reproduces the failure.
  * Shared infrastructure (seeds, `Observed`) lands before per-method changes.
  * Existing public function signatures stay unchanged.
  * The author reviews and commits every change.
* **Out-of-Scope Non-Goals:**
  * Changing the `Chart` trait.
  * New coverage for untested spec properties (soundness, sufficiency, rocks, alliances, movement, footprint size, "apply then view never panics"). Noted as follow-ups.
  * Adding proptest.
  * The `messages` git-branch dependency in `src/conformance/Cargo.toml` and the unreported `rng()` calls in `src/wind`.

## Alternatives Weighed

* **Delete the purity checks outright.** Rejected by all reviewers: the properties are in the spec (Protocol §8.2, Main §10.5), and a twin-chart test checks them by behaviour without relying on the snapshot.
* **Fixed seed range only.** Rejected by author: they want randomness on every run, with the seed reported.
* **Proptest `TestRunner` (option 3).** Deferred: a non-dev dependency for downstream crates, useless shrinking on `u64` seeds, failure files in the source tree, runtime around 10,000 generations at 256 cases.
* **One shared seeded RNG consumed in call order.** Rejected: adding or reordering a test changes every later seed, so old replay seeds stop working.
* **Global panic hook / `catch_unwind` for reporting.** Rejected: the hook is process-wide and races with parallel tests; `catch_unwind` adds code with no benefit unless failures are collected.
* **`CHART_CONFORMANCE_SEED` env var for replay.** Rejected by author: the seed is passed as a function parameter instead.
* **`rand::rngs::StdRng`.** Rejected: not portable across `rand` versions.

## Key Decisions & Staging for Next Steps

Settled:
1. Randomness stays; each failure prints the seed and `Params`.
2. The author commits; the agent stops after each change and waits.
3. Proptest is deferred.
4. Every-seed / some-seed rule adopted: a property that must hold for every seed is randomised and reports its seed; one that holds only for some seeds is rewritten to hold for every seed, or dropped.
5. No pinned seed: every run, CI included, draws fresh seeds with `rand::rng().random()`.
6. No replay through the suite. Every random value is a `C::generate` seed and everything after generation is fixed, so a drop guard prints the property, `type_name::<C>()`, the seed and the `Params` on panic; the downstream group reproduces the world with `C::generate(seed, &params)`. Covers `generate_with` and `check_step`; twin charts share one seed.
7. No seed parameter, no env var, no seed derivation, no custom generator: all 14 public signatures stay unchanged. If a future test draws randomness beyond generation (e.g. random action sequences), revisit derivation then.
8. Verification target: none for now. Changes are checked by compiling, `cargo clippy -- -W clippy::pedantic`, `rustfmt` and review only. A bug-injecting test Chart was preferred by the author but some teams objected; a concrete Chart may be added in a later change. Mitigation: each rewritten test's change description names a concrete Chart bug that would make it fail, so review can check the test is not vacuous.
9. Organisation: one-owner rule. One module per `Chart` method stays. A property lives in the module of the method whose return value it mainly asserts; copies elsewhere are deleted. No cross-cutting modules. `helpers.rs` is not split by role; it keeps its rule (shared by two or more modules, else moved into the one user).
10. Unknown `ShipId`s. The `ship` argument of `validate`, `view_for` and `is_sunken` is stamped by the Admiralty (Protocol §9.1), so tests passing an out-of-roster `ship` are dropped. Replaced by: `validate` rejects actions that name an out-of-roster ship (`Bombard { target }`, `ProposeAlliance { to }`, `AcceptAlliance { proposer }`) without panicking (Main §7.5, §10.3). `learn` with an unknown `to` is unspecified, and the Working Group has finished meeting, so `learn::ignores_unknown_ship` is dropped and the gap is noted in its module docs, not tested.
11. Cross-process determinism (Main §10.1) is out of scope. Only the in-process half is checked (twin charts from one seed, compared with `Observed`); the `generate` module docs cite §10.1 and say why. Rejected: a golden fingerprint (needs a fixed seed, adds public API and upkeep) and re-running the test binary via `current_exe()` (fragile from a library function).
12. `weather_seed::does_not_replay_generation_stream` is rewritten as a labelled heuristic: `generate(chart.weather_seed(), &params)` must not rebuild the same map (no `same_weather` conjunct); a failed generation passes explicitly with a comment. It catches a Chart that exposes its accepted generation seed (e.g. `seed + k` after retries) as the weather seed. The doc comment says Main §2.5 calls full independence undetectable from outside.
13. Formatting: the author's instruction overrides AGENTS.md's `style: format code` commit. The agent runs `cargo fmt` so every change it shows already passes `rustfmt`, and never commits.
14. One plan directory for the whole refactor: `.agents/plans/plan-2026-12-10-003/` holds a single `plan.md` (written before step 0, with a section per step) and a single `result.md` (a section appended after each step). No per-step plan directories.
15. Citation format in doc comments: bold, no `§`: `**Main 2.3**`, `**Protocol 8.2**` (for example `/// **Main 2.3** step 4: …`). Supersedes the `Main §10.5` format suggested in the analysis.
16. Purity tests dropped without replacement. The twin-chart test was rejected: with only `Hold` and `Declare` scriptable, no later round draws randomness, so hidden state advanced by `validate` or `view_for` could not show and the test could almost never fail. Doc comments state that **Protocol 8.2** purity is guaranteed by the `&self` signature unless the implementation uses interior mutability, which the suite does not test. Supersedes the twin-test recommendation in the analysis.

Open: none.

Proposed staging: step 0 (seed-printing guard + `Observed`), then generate → params, map, weather_seed → round, outcome, apply → advance_round → spectator_view, view_for, is_sunken, validate (twin purity) → learn → `all`.


---

# Implementation plan

One `plan.md` and one `result.md` cover the whole refactor. Each step below is one reviewable change; the author commits it, then the next step starts. Every step ends with `cargo fmt`, `cargo clippy -p ap-2026-common-code-conformance --all-targets -- -W clippy::pedantic` and `cargo build`. Every rewritten test's description in `result.md` names a Chart bug that would make it fail.

## Step 0 — shared helpers (no test added or removed)

1. **Seed reporting.** Every `C::generate` call made by the suite goes through one helper that writes the seed, `type_name::<C>()` and the `Params` to stderr just before generating. libtest captures stderr per test and shows it only when the test fails, so a passing run prints nothing and a failing run shows the seed of the world that failed (the last such line before the panic). Covers `generate_with` and `check_step`.
2. **Retry cap.** `generate_with` tries at most 100 fresh random seeds (was 10,000 consecutive ones, on top of the Chart's own rejection sampling) and its panic message says how many it tried.
3. **`Observed`.** One capture of everything observable through the `Chart` API, including `params()` and the map (radius, corners, terrain of every cell, `water_cells` and `clear_cells` order). Its comparison names the field that differs. It replaces `assert_charts_match`, `ChartSnapshot`, `ship_views_eq` and `spectator_views_eq`; the views' own `PartialEq` is used instead of the hand-written comparisons.

Effect on existing tests: both `is_deterministic` tests now also compare the map and params; the purity checks (removed in later steps) use `Observed` until then.

## Step 1 — `generate`

Every test cites Main §2.3 (the step it checks) or §10.1.

1. **Error tests keep only configurations that fail for every seed.** `check_step` takes a list of `Params` and asserts the exact `GenError` for each. The `fails: false` cases of islands, cliffs, rocks and treasure are dropped: they assert "not this error" on a sea with a single free cell, which a correct Chart that samples placements randomly may still miss (seed-dependent), and `assert_ne!` passes when generation fails for any other reason. Cases that need an earlier random placement to succeed first (cliffs or rocks after an island on a radius-2 sea) are replaced by cases that request nothing earlier, so the earlier step cannot fail first.
2. **`fails_with_vision_range_too_high` keeps its accepted case**, as a separate assertion: step 2 is a pure parameter check, so "radius 2, vision 1 is not refused" holds for every seed.
3. **`never_fails_with_disconnected_water` becomes `open_sea_is_connected`:** with no islands, cliffs or rocks all water is clear and the hexagon is connected, so generation must never return `WaterNotConnected`. Holds for every seed; replaces 100 generations with default params, which a correct Chart may fail by exhausting its attempts.
4. **`succeeds_with_default_params` is removed:** `is_deterministic` already calls `generate_with` on the default `Params`, which panics if 100 seeds all fail.
5. **`is_deterministic`** keeps the `Observed` comparison from step 0; its doc says cross-process determinism is out of scope (decision 11).
6. The public `generate` doc states what passing guarantees.
## Step 2 — `params`, `map`, `weather_seed`

1. **`params`**: unchanged test; doc cites **Main 10.2** and **Protocol 2.6** and states the guarantee.
2. **`map`**:
   - Remove `water_iteration_is_deterministic`: it iterates one map twice, which cannot fail even for a `HashMap`. Iteration order is now checked across two same-seed charts by `generate::is_deterministic` through `Observed` (one-owner rule: the property is about `generate`).
   - `clear_water_is_connected`: drop the silent `if clear.is_empty() { return; }`; corners are always clear water, so the set is never empty and the early return could only hide a bug.
   - `corners_lie_on_the_rim_in_order`: drop the `if radius > 0` guard; generation refuses `radius <= vision_range`, so the radius is at least 1.
   - Every check cites its section (**Main 2.1**, **Main 2.3** steps 3–6, **Main 5.1**, **Protocol 2.2**, **Protocol 2.4**); the public doc replaces "Main/Protocol documents" with the guarantee.
   - Not added (new coverage, out of scope): footprint size of one to three cells (**Main 10.2**).
3. **`weather_seed`**:
   - `differs_from_generation_seed`: kept for all sample `Params` (**Main 2.5**).
   - `does_not_replay_generation_stream` rewritten as a labelled heuristic (decision 12): with the default `Params` only (a large sea, so two unrelated worlds matching is negligible), `generate(weather_seed)` must not rebuild the same terrain; if that generation fails, the test passes, with a comment. Compares the terrain of every cell, not `water_cells` (which ignores rock vs clear), and drops the `same_weather` conjunct.
## Step 3 — `round`, `outcome`, `apply`

1. **`round`**: remove `starts_at_one`; the first iteration of `advances_by_one_per_round` already asserts round 1. Cite **Main 6.1** and **Protocol 7**.
2. **`outcome`**:
   - Remove `is_none_at_start`; the first iteration of `is_none_until_round_cap` already asserts it.
   - `is_none_until_round_cap` and the ranking check share one chart (one generation instead of three): play `CAP` hold rounds checking `None` before each, then check the ranking.
   - Ranking check: the reviewers' "`zip` accepts a short ranking" does not apply, because `ranking` is `[ShipStanding; 6]`. Kept as is. Cite **Main 6.6** ("ties broken by identifier") and **Protocol 8** ("ascending ShipId"); Protocol fills in the direction Main leaves open, no conflict.
3. **`apply`**:
   - Ownership note: `apply` returns nothing, so its properties are always observed through other methods. A property stays in `apply` when the action being applied is what the property is about. This clarifies decision 9 for `apply`.
   - `holding_does_not_advance_the_round`: keep the round check (**Protocol 8**: only `advance_round` advances the round); drop the `outcome` check, which cannot fail without `advance_round`.
   - `wrong_declare_does_not_end_the_game`: the game end is detected in `advance_round` (**Protocol 8.2**), so checking `outcome()` right after `apply` passes even for a Chart that ends the game on any Declare. Now plays the whole round (ship 0 declares on its corner, the others hold), checks `outcome()` after `apply` and after `advance_round`. Cite **Main 6.6** and **Main 2.3** step 7 (the Treasure is never a corner).
## Step 4 — `advance_round`

1. **Merge `reports_respect_visibility` and `keeps_views_consistent`** into one run (`reports_and_views_stay_consistent`): they played the same 5 hold rounds on two charts. Ownership: `advance_round` is the method changing state between checks (same reasoning as `apply` in step 3); `view_for` keeps the fresh-chart check. Limitation documented: with everyone holding, nothing moves and few events fire, so this mostly checks that views stay put; meaningful movement is new coverage (out of scope).
2. **`assert_reports_no_leak` moves from `helpers.rs` into `advance_round.rs`**: it has one user (helpers rule). `actual_positions` stays in `helpers.rs` (shared with `assert_views_consistent`).
3. **Its `_ => {}` arm becomes explicit**: `Event` is not `#[non_exhaustive]`, so the match lists `StruckRock` and `Sunk` by name, with a comment saying why they are not checked (their cell is gone once the ship sinks, **Main 5.6**). A new `Event` variant then fails to compile instead of being skipped silently.
4. **`assert_single_recipient` keeps `<= 1`**, now documented: a private event's recipient may have sunk later in the same round and receives nothing (**Main 5.6**).
5. **`is_deterministic` compares whole reports with `assert_eq!`** (`Report` derives `PartialEq + Debug`) instead of length, recipients and events separately.
6. Citations: **Main 5.5** (who is told what), **Main 6.6** (declarations are announced to all), **Main 10.1** / **Main 10.5** Determinism.
## Step 5 — `spectator_view`, `view_for`, `is_sunken`, `validate`

1. **Purity checks removed** (decision 16): `assert_pure` in `validate`, and the `Observed` before/after in `view_for` and `is_sunken`. `Observed` stays for the determinism tests; its doc no longer mentions "a call left a chart unchanged".
2. **Unknown-`ship`-argument tests removed** (decision 10): `view_for::unknown_ship_has_no_view`, `is_sunken::unknown_ship_leaves_chart_untouched`, `validate::rejects_unknown_ship`.
3. **New `validate::rejects_out_of_roster_ids_in_actions`**: `Bombard { target }`, `ProposeAlliance { to }` and `AcceptAlliance { proposer }` naming `ShipId(6)` or `ShipId(255)` are rejected (any `Rejection`; the spec does not name one) (**Main 7.5**, **Main 10.3**).
4. **Corner placement owned by `spectator_view`** (**Main 5.1**, **Protocol 2.2**). `view_for` drops its corner assertions: `ships_start_afloat_on_their_corner` → `ships_start_with_initial_state` (full hull, not moored, no ally, no clues, **Main 5.2**); `ships_see_no_rival_in_round_one` checks the viewer sees itself and no rival, without restating the corner. A ship's own position still has to match the spectator view through `assert_views_consistent`.
5. **`ships_see_no_rival_in_round_one` kept** as a check that does not depend on `geometry::visible`: **Main 5.1** says no ship starts in sight of another for any valid `Params` (adjacent corners are `archipelago_radius` apart and the radius exceeds the vision range).
6. **`is_sunken`** keeps `nobody_starts_sunk` (**Main 5.2**).
7. Remaining `validate` checks keep their logic, with citations: `AskClue` needs mooring (**Main 5.3**), `BreakAlliance` needs an alliance (**Main 5.7**), `Hold` always legal (**Main 5.3**), `Declare` legal at any time (**Main 6.6**).
## Step 6 — `learn`

1. **Remove `ignores_unknown_ship`** (decision 10). The public doc says that `learn` with an out-of-roster `to` is unspecified and not tested.
2. **Merge `records_clues` and `never_forgets_clues`** into `records_and_keeps_clues` on one chart: after learning a first clue the ship holds it; after learning a second it holds both (**Main 3.2**: a Clue is kept for the rest of the game; **Main 10.5** Clues: the set never shrinks). Before, `never_forgets_clues` already re-checked what `records_clues` checked, on a second chart.
3. **`does_not_count_as_full_clues` → `learned_clues_do_not_change_ranking`**, the literal **Main 10.5** Ranking property ("ranks exactly where it would have without them"): two charts from one seed, the learner is sent a true clue on one only, both play `cap` hold rounds, and the two outcomes must be equal and present. Before, it asserted `full_clues == 0` for everyone, which a Chart could pass while still reordering the ranking.
4. **`hold_rounds` moves from `helpers.rs` into `learn.rs`** (single user after step 3).
5. The test clue (`Within` the origin, radius `archipelago_radius + 1`) holds for every cell; its doc says a Chart never issues it, because a Clue that rules out nothing cannot help narrow the sea to one cell (**Main 4.1**).
## Step 7 — `all`

1. **Run order**: `all` stops at the first panic, so a module should run after the methods its checks rely on. New order: `generate`, `params`, `map`, `weather_seed`, `is_sunken`, `spectator_view`, `view_for`, `validate`, `apply`, `round`, `outcome`, `advance_round`, `learn`. Changes: `spectator_view` before `view_for` (`assert_views_consistent` compares against it); `validate` and `apply` before `round` and `outcome` (both play `Hold` rounds).
2. **Public doc of `all`** states what passing guarantees, how to call it (from a `#[test]`), and how to read a failure (the last `[conformance]` line on stderr gives the seed and `Params`; rebuild with `C::generate(seed, &params)`). No `all_with_seed` (decision 7).
3. **`conformance/mod.rs` doc** records the conventions for future changes: one-owner rule (decision 9, with the `apply` / `advance_round` clarification), every-seed rule (decision 4), and the citation format (decision 15).

