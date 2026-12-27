# Result: a false failure in `outcome`, and the checks a review found missing

## Changes

- `outcome.rs`, fix: ship 5 returns to its corner after collecting the clues, so it cannot plug a strait.
- New checks, as listed in `plan.md`. The public functions and their signatures are unchanged.
- `helpers.rs`: `sail_to_island`; `treasure_candidates` moved here from `apply.rs`; `sea_with_open_rock` takes `Params`;
  `assert_views_consistent` also checks the embedded views and sunk ships.

## Validation

- `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -W clippy::pedantic -D warnings`, the workspace tests
  and `cargo doc` of the crate with `-D warnings`: clean. These do not run the suite: the repository has no `Chart`.
- The suite ran on a throwaway chart outside the repository:
  - False failure: 3 in 7,971 runs of `outcome` before, 0 in 34,100 with the fix alone, 0 in 22,287 with the new checks.
  - `validate`, `apply` and `advance_round`: no failure in over 8,000 runs each. Whole suite: none in 1,000.
  - 76 planted bugs, 10 runs each: 68 always caught, 1 caught 7 times out of 10, 7 never caught.
  - 15 alternative readings of the spec: 13 pass. The two refused were refused before (plan-2026-12-22-001).
- Not run on any group's real Chart.
- An unused import was removed after those loops; the suite was then run once more, and passed.

## What is still not caught

- Sometimes: a Treasure next to land. It shows only in worlds where the Treasure happens to be there.
- Never: a generator that does not retry; berth limits ignored; repairs reported but not applied; visitor histories
  dropped; actions applied after a win; a win overwritten by a later one; a weather seed equal to the seed plus one.
  From outside they look like a legal chart, or the spec leaves the behaviour open.

## Choices to know about

- At most three cells per island comes from the notes of the table of defaults (**Main 10.2**); **Main 2.3** only says
  "small".
- `validate` must reject, and `view_for` return `None`, for a ship outside the roster. The spec asks this of the
  Admiralty (**Main 10.3**), not of the Chart by name.
- `SpectatorView::events` must hold at least the reports of the round just closed; older ones may be there too.
- A berth that is never freed is missed at an Island with more than five berths (four when the ship sinks).

## Questions and answers

- *Assistant:* "Should I fix the false failure in `outcome` and add the missing chart checks?" *Author:* "fix both".
