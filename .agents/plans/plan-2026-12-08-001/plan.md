# Plan: assess the views integration tests

> Retroactively recorded on 2026-12-08 to satisfy `AGENTS.md` for a prompt that
> was answered before this workflow was followed.

## Goal

Determine whether the existing `src/views/tests/` suite was correct and
complete for the `views` crate, and report blocking issues and coverage gaps
without modifying repository files.

## Steps

1. Read the public API under `src/views/src/` to identify the contracts that
   the tests were supposed to verify.
2. Read `view_test.rs`, `rejection_test.rs`, `traits_test.rs`,
   `keyedsource_test.rs`, `shipposition_test.rs`, and `common/mod.rs`.
3. Reproduce the test-target compile failures in a scratch copy with a stub
   `shared::Report`/`Event`, because the real crate does not build without
   them on this branch.
4. Classify the findings as blocking errors, missing coverage, or redundant /
   misleading tests.
5. Report the assessment in the conversation. Do not edit repository files.

## Validation

- Run `cargo test -p ap-2026-common-code-views --no-run` and record the first
  failure.
- Run the same command in the scratch copy with the stub types to expose the
  test-target errors behind the missing `Report`.
- Check `cargo fmt --all -- --check` and note formatting state.

## Out of scope

- Fixing the tests.
- Resolving the missing `shared::Report` type.
