# Plan: play full rounds in the `validate`, `apply` and `advance_round` checks

## Problem

The three checks only ever play `Hold` and `Declare` on a fresh chart. No check applies `Move`, `Moor`,
`AskClue`, `Bombard`, or any alliance action, so most `Rejection`s, state changes and `Event`s are untested.

## Approach

Every scenario follows the order of business of **Protocol 7.2**: validate and apply each action back to back,
close the round with `advance_round`, then check the result. The public functions stay the same. Ownership:

- `validate`: which actions are legal, in states reached by playing (wind, land, occupied cell, range,
  proposals, allies, sunk ships), and that a rejection leaves the state untouched.
- `apply`: the state after the round closes (position, hull, sinking, ally, clues, mooring, winning `Declare`).
- `advance_round`: the reports of the round and who receives them, plus determinism and state invariants over
  a game of random legal actions.

## Steps

1. `helpers.rs`: `play_round`, `act`, `sail` (walks a ship over clear water, waiting out the wind), `approach`,
   `small_sea`, and small state readers. `wind` becomes a dependency, needed for the wind rule.
2. Rewrite the three modules, one worker per file.
3. Build a throwaway reference `Chart` outside the repository, run the suite on it many times (seeds are
   random), then break it on purpose to see the checks fail.
4. `cargo fmt --check`, `cargo clippy`, `cargo doc`, `cargo test --workspace`; write `result.md`. No commit.

## Rules

- A property must hold for every seed and every conforming Chart. Where the spec names no `Rejection`, any
  rejection is accepted; where several reasons apply at once, the scenario is changed so that only one does.
- Islands are each group's own: the checks may not assume when one accepts a ship or what it answers.
