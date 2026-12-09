# Plan: review `view_test.rs` and the other views tests

## Goal

Review the current `src/views/tests/` files, explain the missing helper
functions in `view_test.rs`, and produce a complete change list without editing
any test file. Also identify the big problems in the other test files.

## Steps

1. Read `src/views/src/views.rs`, `traits.rs`, and `rejections.rs` to recover
   the contracts the tests are supposed to check.
2. Read all files under `src/views/tests/` and record compile errors,
   duplicated coverage, missing coverage, and misleading comments.
3. Reproduce the test-target compile errors in a scratch copy with a stub
   `shared::Report`/`Event`, since the real crate currently does not build.
4. Write the full change list for `view_test.rs`, including the purpose of each
   missing helper (`empty_positions`, `empty_views`, `spectator`, `report`).
5. Review `common/mod.rs`, `rejection_test.rs`, `traits_test.rs`,
   `keyedsource_test.rs`, and `shipposition_test.rs` for big problems.
6. Report the findings in the conversation. Do not edit test or source files.

## Validation

- Scratch-copy `cargo test -p ap-2026-common-code-views --no-run` with a stub
  `Report`/`Event` to expose test-target errors.
- `cargo fmt --all -- --check` and Clippy are checked where the current build
  allows it.
- No repository test/source files are modified by this task.
