# Plan

Implement the Admiralty conformance suite described in
[admiralty_conformance.md](admiralty_conformance.md), with the review findings resolved as below.
Only files under `src/conformance/src/` change; `Cargo.toml` does not.

## Changes from the reviewed design

Applied from the review reports (Stage 8 simplifications plus the compile fixes):

1. **One plain `StubChart`** (Stage 5 ZO-M1). No `Scenario` trait, no marker types, no per-scenario
   rules. A scenario is a harness-side value: a name, a fixed seed and six Ship scripts.
2. **Count `apply` calls, not `validate` calls** (Stage 8 N2). Each validated action carries the
   number of applies made so far; `apply` panics if another apply came in between (Protocol 7.2,
   8.1). Speculative `validate` calls (Protocol 8.2) no longer trip it, and no interior mutability is
   needed (Stage 9 B4).
3. **Fixed seed per scenario, plain `Debug` on `GameRecord`** (Stage 8 N1). Failures can be
   reproduced; Protocol 12.2 governs a component's game logs, not suite diagnostics.
4. **Stub weather seed is `!seed`** (Stage 8 N3), so `welcome` can check it differs from the
   generation seed (Protocol 5.2).
5. **No replay check** (Stage 5 ZO-M4, Stage 8 A1). Determinism compares two runs.
6. **Compile fixes** (Stage 9): `Admiralty: 'static`; stub `ChartMap`/`concrete_map` under the
   feature; `#[must_use]` and `# Errors` docs; the `all` example is `ignore`; ship loop borrows its
   manager.
7. **Broken Admiralties** use a crate-private `Faults` value read by the reference; each test calls
   the check it targets (Stage 9 M1).
8. **`Dead` Ship** endpoints are dropped by the harness before the Admiralty starts (Stage 9 M4).
9. **Hostile Ship 0** plays `Move` to the origin (Stage 9 M2).
10. **Ship-thread transcripts** are collected through a channel with a time limit, and are not
    collected after an Admiralty timeout (Stage 7 M3, minimal form).
11. **The game-ending round:** only submissions processed before the ending `apply` are recorded.
    The `game_over` check does not assert which message precedes `GameOver` in Sequential mode
    (Stage 8, narrowed ZO-M3).

Kept from the author's decisions: rejected and timed-out turns are recorded as `Hold`; `GameOver`
is sent right after the `apply` that ends a Ship's game, with no `RoundResult` for that round.

Deferred: the `ForgedToken` script (`TurnToken` exposes no value; it will be updated later), the
all-sunk scenario, the conflict-order check (Protocol 13.2).

## Files

* `src/conformance/src/lib.rs`: `pub mod admiralty;`.
* `src/conformance/src/admiralty/mod.rs`, `admiralty_trait.rs`, `record.rs`.
* `src/conformance/src/admiralty/conformance/{mod, all, welcome, rounds, rejections, mail,
  game_over, chart_use, determinism}.rs`.
* `src/conformance/src/admiralty/conformance/helpers/{mod, harness, stub_chart, ships}.rs`.
* `src/conformance/src/admiralty/tests/{mod, reference, broken}.rs`.

## Validation

The four CI commands from CLAUDE.md, plus `cargo doc` with `-D warnings` and `--all-features`.
