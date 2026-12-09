# Plan: propose corrections for the views integration tests

> Retroactively recorded on 2026-12-08 to satisfy `AGENTS.md` for a prompt that
> was answered before this workflow was followed.

## Goal

Provide a concrete, reviewable solution for every problem found in the `views`
integration tests, without immediately rewriting the repository files.

## Steps

1. Resolve or isolate the `shared::Report` blocker in a scratch copy so the
   test targets can be compiled.
2. Propose fixes for the compile errors in `rejection_test.rs`.
3. Replace manual variant lists with exhaustive matches that fail to compile
   when a new variant is added.
4. Add coverage for `KeyedSource` (`iter`, `get`, ordering, equality) and
   `SpectatorView` (`ship_position`, `ship_views`, `events`, empty case).
5. Strengthen `ShipStatus`, `ShipView`, and `EntityId` tests.
6. Remove redundant, tautological, or representation-dependent tests.
7. Present each proposed change in the conversation and let the user decide
   which ones to apply.

## Validation

- Prototype the proposals in a scratch copy with a stub `Report`/`Event`.
- Run `cargo test -p ap-2026-common-code-views` in the scratch copy.
- Run `cargo clippy -p ap-2026-common-code-views --all-targets -- -W
  clippy::pedantic -D warnings` in the scratch copy.
- Run `cargo fmt --all -- --check` in the scratch copy.

## Out of scope

- Editing the repository before the user approves the proposals.
