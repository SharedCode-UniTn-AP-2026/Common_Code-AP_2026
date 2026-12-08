# Plan: complete the missed `AGENTS.md` workflow and implementation notes

> This is the plan for the current prompt. It was written before making any
> repository changes.

## Goal

Retroactively apply the `AGENTS.md` requirements to the last prompts, and do
nothing else:

- create the missing plan directories and their three documents;
- add doc comments to public test helper items;
- document every panic in those helpers;
- run `rustfmt` until it passes;
- make atomic, conventional commits.

## Steps

1. Reconstruct the plan directories for the earlier prompts:
   - `001`: assess the views tests.
   - `002`: propose corrections for the views tests.
   - `003`: review `view_test.rs` and the other test files (the existing
     `plan-2026-12-08-001`, renumbered to keep chronological order).
   - `004`: this compliance task.
2. Save each original prompt verbatim as `initial-prompt.md`; the prompts are
   recovered from the local session transcript.
3. Audit the public items introduced by the test work. The only undocumented
   public items are in `src/views/tests/common/mod.rs`.
4. Add doc comments that state what each helper guarantees.
5. Add `# Panics` sections for:
   - `ArraySource::iter` and `ReversedSource::iter` when `N > 256`;
   - `ArraySource::get` and `ReversedSource::get` when the key is out of
     bounds;
   - `MapSource::get` when the key is absent.
6. Run `cargo fmt --all` and verify with `cargo fmt --all -- --check`.
7. Run the available validation. The crate still has the pre-existing
   `shared::Report` blocker, so compilation is expected to fail at that import;
   do not fix it in this task.
8. Write `result.md` with the changes, validation, and Q&A.
9. Commit atomically with conventional messages.

## Out of scope

- Fixing the `view_test.rs` missing helpers.
- Fixing the `rejection_test.rs` compile errors.
- Adding or resolving `shared::Report`/`Event`.
- Any test-behavior change.
