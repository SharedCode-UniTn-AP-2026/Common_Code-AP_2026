# Result: review `view_test.rs` and the other views tests

## Changes

No repository test or source files were modified. This task produced a review
and a change list only.

## Findings

- `view_test.rs` does not compile because `empty_positions`, `empty_views`,
  `spectator`, and `report` are referenced but never defined. It also has unused
  `Clue`/`Round` imports and is missing `Report`/`Event` imports.
- `view_test.rs` still misses the `owned_clues`/`ally` cases in `ShipStatus` and
  does not isolate `ShipView::ship_status` from `ShipView::view`.
- `rejection_test.rs` has three compile errors from struct-variant payloads
  (`RoundError::WrongRound`, `Rejection::AlreadyAllied`), an empty import, and
  several old duplicate/tautological tests that should be removed.
- `traits_test.rs` still contains the stale fat-pointer size test, which tests
  Rust's representation rather than `ShipPosition`, and duplicates the newer
  `shipposition_test.rs`.
- `keyedsource_test.rs` and `shipposition_test.rs` are broadly correct. The
  second direction of the cross-type equality assertion in
  `keyedsource_test.rs` is redundant and its comment is misleading.
- `common/mod.rs` is sound; it provides the `ArraySource`, `MapSource`,
  `ReversedSource` test doubles and compile-time trait assertions.
- The crate itself still imports `shared::Report`, which does not exist on this
  branch. This blocks every test target until `Report`/`Event` are resolved.

## Validation

- Scratch copy with a stub `shared::Report`/`Event`: the proposed corrections
  compile and pass 26 tests (7 keyed source, 6 rejection, 1 ship position,
  4 entity ID, 8 view).
- Clippy pedantic passes in the scratch copy after formatting.
- `cargo fmt --all -- --check` reports formatting diffs in the current test
  files; `cargo fmt` is required.

## Questions and answers

- **Q:** Why do `empty_positions`, `empty_views`, `spectator`, and `report`
  exist?
  **A:** They are test data builders. `SpectatorView` contains boxed
  `KeyedSource` trait objects, so tests need a concrete source. `ArraySource`
  is that source; `empty_positions`/`empty_views` build the six-slot tables and
  `spectator` wraps them into a `SpectatorView`. `report` builds the `Report`
  values needed to test the `events` field.
- **Q:** Why not keep the `Report` struct in the test file?
  **A:** It is a different type from `shared::Report`, so it cannot populate
  `SpectatorView::events`. The real type must be resolved in `shared` or
  `messages`.

## Workflow note

This task was originally recorded as `plan-2026-12-08-001`. During the
retroactive `AGENTS.md` audit it was renumbered to `003` so the four prompt
directories appear in chronological order. Its contents were not otherwise
changed.
