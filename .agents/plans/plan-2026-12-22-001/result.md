# Result: play full rounds in the `validate`, `apply` and `advance_round` checks

Not committed: the author commits.

## Changes

- `validate.rs`: every kind of action is judged, in states reached by playing: the wind over 60 rounds, land, rocks,
  occupied cells, mooring, bombard range and line of sight, proposals, allies, sunk ships. Validating changes nothing.
- `apply.rs`: every kind of action is played and the state is checked after the round closes (sinking, inheritance and
  breaking an alliance also right after `apply`). Includes winning the game with a right `Declare`.
- `advance_round.rs`: the reports of every kind of action and who receives them. A random game of up to 100 rounds
  checks the **Main 10.5** invariants and is replayed on a second chart; it replaces the old determinism check.
  The old `Fired` recipient check ignored the sight of an ally (**Main 5.7**); the new one counts it.
- `helpers.rs`: `play_round`, `act`, `sail`, `approach`, `wait_for_wind`, `moor`, `small_sea`, `sea_with_open_rock` and
  state readers. `hold_all` is gone; `universal_true_clue` and `owned_clues` moved here from `learn.rs`.
- `all.rs`: `round` and `outcome` now run before `validate`, which relies on them.
- `Cargo.toml`: new workspace dependency `wind`, needed for the wind rule.

The public functions and their signatures are unchanged.

## Validation

- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets`, `cargo test --workspace --all-targets` and
  `cargo doc` of the crate with `-D warnings`: clean.
- The repository has no `Chart`, so the suite ran on a throwaway one written from the spec, outside the repository:
  - 2000 iterations of every check with random seeds: no failure.
  - 34 planted bugs, one at a time, each tried 5 times: the new three checks caught 34, every time. The old three
    checks, tried once per bug, caught 3.
  - 15 alternative readings of the spec: 13 pass. The two refused are listed below.
- Not run on any group's real Chart.

## Choices to know about

- `AskClue` while moored must be accepted, even if the Island then refuses (**Main 5.3**, **Protocol 11.1**). The doc of
  `Rejection::IslandRefused` in `views` says it also covers `AskClue`, which contradicts the spec. Not changed.
- Firing on oneself must be rejected: the doc of `Action::Bombard` says "another Ship"; Main does not say it outright.
- `Hit` must reach the shooter only (as the old check required); Main does not say the victim may not get it.
- An Island that refuses a ship for 5000 rounds in a row fails, as refusing forever (**Main 4.1**).

## Left out

- `Outcome::AllSunk`, and a ranking with sunk ships or clues: they belong to `outcome`.
- `Repaired`, `Visitors` and `Missed`: only their recipients are checked, when they occur.
- Docs of ten other checks still say "100 random seeds", while `MAX_ATTEMPTS` is 1000. That was so before this change.

## Questions and answers

- *Author:* "a proposal doesn't need to come from both parts, it's sufficient that only one of them does". The scenarios
  that form an alliance (`alliances_are_announced`, `judges_allied_ships`) had both ships propose; now one proposes and
  the other accepts. Only `judges_proposals` still has two ships propose to each other, to check the rule of
  **Main 5.7** that this alone does not ally them. The validation above was repeated after the change.
