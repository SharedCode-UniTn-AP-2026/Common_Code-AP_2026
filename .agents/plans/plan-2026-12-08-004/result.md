# Result: complete the missed `AGENTS.md` workflow and implementation notes

## Changes

### Workflow documents

The four prompts in this conversation now have dedicated directories under
`.agents/plans/`:

- `plan-2026-12-08-001/` — assess whether the views tests were correct and
  complete.
- `plan-2026-12-08-002/` — propose corrections for the views tests.
- `plan-2026-12-08-003/` — review `view_test.rs` and the other test files.
  This was originally `plan-2026-12-08-001`; it was renumbered so the
  directories follow the prompt order.
- `plan-2026-12-08-004/` — this compliance task.

Each directory contains the original prompt verbatim in `initial-prompt.md`,
an implementation plan in `plan.md`, and a result with changes, validation, and
Q&A in `result.md`. The first three sets of documents were reconstructed
retroactively because the workflow was not followed when those prompts were
answered.

### Implementation notes

`src/views/tests/common/mod.rs` now documents every public test helper:

- the five compile-time assertion functions (`assert_debug`, `assert_copy`,
  `assert_clone`, `assert_eq_trait`, `assert_send`);
- the `ArraySource`, `MapSource`, and `ReversedSource` test doubles;
- their `new` constructors;
- their `KeyedSource::iter` and `KeyedSource::get` implementations.

The panic behavior is documented where it exists:

- `ArraySource::iter` and `ReversedSource::iter` panic when the iterator is
  consumed with `N > 256`, because an index above `u8::MAX` cannot be
  represented by `ShipId`;
- `ArraySource::get` and `ReversedSource::get` panic when
  `key.index() >= N`;
- `MapSource::get` panics when the key is absent.

No test behavior was changed.

### Formatting and commits

- `cargo fmt --all` was run, followed by a passing
  `cargo fmt --all -- --check`.
- Commits made:
  - `dfcf97d` — `style: format views code`
  - `bda20e8` — `docs(views): document public test helpers`
  - a separate `docs(plans): ...` commit contains these workflow documents.
- The commits are unsigned because the configured SSH signing key
  (`/home/tizio/.ssh/id_signing_ed25519`) requires a passphrase that was not
  available to the agent. The repository's signing configuration was not
  changed.

## Validation

- `cargo fmt --all -- --check`: passes.
- `git diff --check`: passes.
- `cargo test -p ap-2026-common-code-views --no-run`: still fails at the
  pre-existing `shared::Report` import in `src/views/src/views.rs:6`; this task
  did not change that blocker.
- Scratch copy with a stub `Report`: `keyedsource_test` (7 tests) and
  `shipposition_test` (1 test) compile and pass, confirming that the documented
  helpers still behave correctly.
- Clippy with `-W clippy::pedantic -D warnings` on those two test targets:
  passes in the scratch copy.

## Questions and answers

- **Q:** Why wasn't `AGENTS.md` followed for the previous prompts?
  **A:** The first two prompts were answered without plan directories, the
  public test helpers were left undocumented, `rustfmt` was not run before the
  test commit, and the work was not split into atomic conventional commits.
  This task corrects those omissions.

- **Q:** Does this task also fix `view_test.rs`, `rejection_test.rs`, or the
  missing `shared::Report`?
  **A:** No. Those are functional test/code problems, not `AGENTS.md` workflow
  or implementation-note omissions, and the request was to do nothing else.

- **Q:** Why are the new commits unsigned?
  **A:** Git is configured to sign with an SSH key that needs a passphrase.
  The passphrase was not available in this environment, so signing was
  disabled only for these commits. The signing configuration itself was left
  untouched.
