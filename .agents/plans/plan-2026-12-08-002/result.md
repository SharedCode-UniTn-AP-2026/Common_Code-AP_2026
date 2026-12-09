# Result: propose corrections for the views integration tests

## Changes

No repository files were modified. The output was a set of proposed patches and
explanations for the user to evaluate.

## Proposed corrections

- Fix `RoundError::WrongRound` patterns and values to use `{ open }`, and
  `Rejection::AlreadyAllied` to use `{ with }`.
- Remove stray imports and move module docs to the top of the file.
- Use exhaustive `match` helpers to keep variant coverage in sync with the
  enums.
- Add `ArraySource`, `MapSource`, and `ReversedSource` test doubles.
- Add `KeyedSource` tests for ordering, lookup, cross-implementation equality,
  order sensitivity, empty sources, and `Send`/`Debug`.
- Add `SpectatorView` equality tests for each field, event ordering, the empty
  case, and cross-implementation keyed sources.
- Add the missing `view_test.rs` data builders (`empty_positions`,
  `empty_views`, `spectator`, `report`) and cover `owned_clues`, `ally`, and
  `ShipView::ship_status`.
- Replace the fat-pointer test with a real `ShipPosition` behavior test.
- Format the files and remove Clippy `assert_is_empty` / `clone_on_copy`
  findings.

## Validation

- Scratch copy with a stub `shared::Report`/`Event`: 26 tests passed.
- Clippy pedantic was clean after formatting in the scratch copy.
- `cargo fmt --all -- --check` was used before and after the prototype.

## Questions and answers

- **Q:** Can you fix all the problems you listed by giving the solution to each
  one, without immediately rewriting the code?
  **A:** Yes. Each correction was presented in the conversation as a concrete
  snippet, with the `shared::Report` dependency called out as the only blocker
  that could not be solved inside the test files alone.
