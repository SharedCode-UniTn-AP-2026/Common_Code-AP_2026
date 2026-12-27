# Result: `AllSunk` and rankings in the `outcome` check

Not committed: the author commits.

## Changes

- `outcome.rs`, two new scenarios; the public signature is unchanged:
  - `ends_when_every_ship_has_sunk`: the six ships sink on rocks, highest id first. No outcome while one is afloat,
    then `AllSunk` with the right ranking and sinking rounds.
  - `ranks_by_full_clues_held`: a game to the round cap with clues earned from the Islands, sent, sent twice,
    inherited and invented, and one ship sunk by a rival.
- `all.rs`: `outcome` runs after `advance_round`, whose reports it reads.

## Validation

- `cargo fmt --check`, `cargo clippy --workspace --all-targets`, `cargo doc` with `-D warnings`,
  `cargo test --workspace --all-targets`: clean.
- On the throwaway chart of plan-2026-12-22-001 (outside the repository), with random seeds:
  - 2000 iterations of every check: no failure.
  - 12 new planted bugs in the ranking and the end of the game: `outcome` caught each one, 5 times out of 5.
  - All 46 planted bugs are caught by `validate`, `apply`, `advance_round` and `outcome` together, 5 times out of 5.
  - The 15 alternative readings of the spec give the same result as before: 13 pass.
- Not run on any group's real Chart.

## Choices to know about

- The spec sets no limit on how long an Island may delay its full clue. The check makes seven visits, from 25 to 1600
  rounds of asking, then fails.
- The full clue is recognised as the last one given before `IslandResponse::NothingMore`, so an Island that never
  answers `NothingMore` fails (**Main 4.1**: it must be able to say it has nothing further to offer).
- The last ship sinking in the very last round is not tested: the spec does not say whether that is `AllSunk` or
  `RoundCap`.

## Questions and answers

None.
