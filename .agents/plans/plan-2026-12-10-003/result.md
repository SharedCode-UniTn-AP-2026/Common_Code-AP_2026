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
