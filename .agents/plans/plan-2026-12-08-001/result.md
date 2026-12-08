# Result: assess the views integration tests

## Changes

No repository files were modified. This was a review-only task.

## Findings

- The tests were not correct or complete as they stood.
- `src/views/src/views.rs` imports `shared::Report`, which does not exist on
  this branch, so the crate and every test target fail before the tests run.
- `rejection_test.rs` had its own compile errors: undefined `BTreeSet`/`Event`,
  `//!` module docs after an item, an unused `Round` import, and struct-variant
  payloads used without their fields.
- `KeyedSource` and `SpectatorView` behavior were untested.
- `ShipStatus::Afloat::owned_clues` and the `ally` identity were not varied.
- `ShipView::ship_status` was not isolated from `ShipView::view`.
- `ShipPosition` only had a fat-pointer size test, not a behavior test.
- CI hygiene issues existed: formatting diffs, Clippy `assert_is_empty`, and
  `clone_on_copy`.

## Validation

- `cargo test -p ap-2026-common-code-views --no-run` failed at the missing
  `shared::Report` import.
- In a scratch copy with a stub `Report`/`Event`, the 13 existing tests passed,
  confirming that the failures were coverage and compile issues rather than
  wrong assertions.
- `cargo fmt --all -- --check` reported diffs.

## Questions and answers

- **Q:** Are these tests correct and complete for the `views` crate?
  **A:** No. The crate did not build, the test targets had additional compile
  errors, and the two pieces of real behavior (`KeyedSource` and
  `SpectatorView::eq`) were not covered.
