# Result: Admiralty conformance suite

## Changes

All under `src/conformance/src/` (scope: `src/conformance` and `.agents` only). `Cargo.toml` unchanged.

- `lib.rs`: `pub mod admiralty;` and a crate doc line for it.
- `admiralty/mod.rs`: module doc (how a team runs the suite), re-exports.
- `admiralty/admiralty_trait.rs`: `Admiralty` trait (`play<C: Chart>(seed, params, mode, channels) -> Result<(Outcome, GameRecord), GenError>`), `welcome_map` (any `Map` → `DefaultMap`).
- `admiralty/record.rs`: provisional `GameRecord` / `Turn` (Protocol 12.4).
- `admiralty/conformance/`:
  - `all.rs`: `all`, `all_with(params)`, `default_params()` (round cap 5, deadline 200 ms), minimum `Params` check (cap ≥ 3, deadline ≥ 50 ms, radius 1..=64).
  - `welcome.rs`, `rounds.rs`, `rejections.rs`, `mail.rs`, `game_over.rs`, `chart_use.rs`, `determinism.rs`: one public check each, both turn modes.
  - `helpers/stub_chart.rs`: one plain `StubChart` with a fixed rule table; its `apply` panics if another `apply` came after the action's `validate`.
  - `helpers/ships.rs`: scripted Ships (on time or never): `OnTime`, `Silent`, `Dead`, `StaleToken`, three over-limit mailers, `Mailer`.
  - `helpers/harness.rs`: runs one game on threads, with a time budget; turns an Admiralty panic, error, hang or leaked channel into a named failure.
  - `helpers/mod.rs`: six scenarios with fixed seeds (Calm, Stragglers, Hostile, Post, Treasure, Broadside) and `fail`.
- `admiralty/tests/`: reference Admiralty (`reference.rs`) and five broken variants (`Fault` enum), each caught by its targeted check.

## Departures from the reviewed design (per "fix all the other with what you suggested")

As listed in `plan.md`: one plain stub instead of a type per scenario; the stub counts applies; fixed seed per scenario; no replay check; `Faults` became a `Fault` enum (clippy `struct_excessive_bools`); `Script` has a hand-written `Debug` so failures name the script instead of a function address.

## Deferred

- Forged-token rejection (`shortcut:` comment in `HOSTILE`): waiting for the `TurnToken` update.
- All-sunk scenario, conflict-order (Protocol 13.2) check; the reference uses a plain rotation, marked `provisional`.
- Logging checks (no `logging` dependency, per the decision on `Cargo.toml`).
- Cartographer.

## Validation

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --workspace --all-targets -- -W clippy::pedantic -D warnings`: pass.
- `cargo test --workspace --all-targets`: pass (conformance admiralty: 8 tests, about 4.3 s).
- `cargo doc --workspace --no-deps --all-features` with `RUSTDOCFLAGS=-D warnings`: pass.
- `cargo test --workspace --doc --all-features`: pass.
- Admiralty tests repeated 5 times with `--all-features`: all pass.
- Each broken Admiralty fails for its intended reason (checked from the panic text): missing Welcome, two GameOvers, the stub's stale-apply panic, Admiralty panic, time budget exceeded.
- Not passing, and not caused by this change: `cargo clippy ... --all-features` flags `chart/chart_trait.rs:55` (missing backticks). CI does not run clippy with `--all-features`.

## Questions and answers

1. Q: Which workflow? A: brainstorm; scope narrowed to Ship ↔ Admiralty, then to the Admiralty's basic functions; Cartographer ignored.
2. Q: What does the team supply / get back? A: only the Admiralty; it returns the outcome and the log (record).
3. Readiness gate: "Review with Goldfishes".
4. Q: Map type in `Welcome`? A: `geometry::DefaultMap`. The Admiralty gives `Params` to the Chart; use `Params::default()`. Holds appear in the record; message order follows the finalized action order (details later).
5. Q: Which `Params`? A: `with_*` builders, lower defaults, tester can override.
6. Brainstorm handoff: "Proceed to egm-draft". Drafting: overview approved; stub: "A: Type per scenario"; technical plan and alternatives approved; end order: "A: GameOver at once".
7. Implementation section: comment "i would not modify it" on `Cargo.toml`, then "i approve everything" (no logging in the reference).
8. Brief vs draft: "Keep 1, restore replay"; save to the plan folder.
9. Review: background files "use the protocol and the brief"; "Interactive, all stages"; stages 5 to 9 advanced; "Conclude review".
10. "start coding on it, for the turntoken it will be updated later on, fix all the other with what you suggested": implemented as above.
