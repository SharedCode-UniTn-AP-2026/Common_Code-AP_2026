# Result: conformance suite for `Island`

## Changes

- `src/conformance/src/island/`: new public function `conformance::island::all::<I>()`, with the checks of `plan.md`.
- `src/conformance/tests/island.rs`: five legal Islands and 25 Islands with one planted bug each.
- `src/conformance/src/lib.rs`: declares the module. No dependency added, no existing check changed.

## Validation

- `cargo fmt --check`, `cargo check`, `cargo clippy -- -W clippy::pedantic -D warnings`, the workspace tests, the
  doctests and `cargo doc` with `-D warnings`: clean.
- The tests of the suite, repeated 54 times because games are random: no failure. Every planted bug was caught each
  time, by the check meant for it.
- Not run on any group's real Island.

## Choices to know about

- Once a ship has the original clue, `ask_clue` must answer `NothingMore`. **Main 4.1** says an Island must be able to
  tell a ship it has nothing left, and a ship sees no other answer that says so.
- "Eventually" (**Main 4.1**) means before the round cap, as the author decided. With the default `Params` (200 rounds)
  each ship, alone, must get the original by the last round. Then all six in turn, in a game of 1,200 rounds.
- The ship is at the Island from round 1: sailing there is not counted.
- After a weakened clue the ship leaves and comes back. After `Refused`, staying or coming back must work.
- An Island whose price grows with `round_cap` (more than about a sixth of it per ship) fails the game of six in turn.
- Weakening is checked on the cells of the map, not beyond it.
- The wait reset (**Protocol 8.2**) is judged from outside: it fails only if the new wait is, in every game, exactly
  what was left of the old one.
- "Must not panic" on a broken precondition comes from the docs of the `Island` trait, not from the PDF.

## What is not caught

- A wait not reset, at an Island whose waits are under five rounds or that turns back a ship that left.
- Randomness from the clock that did not change between two replays.
- Ships outside the roster and rounds near `u32::MAX`: the documents do not say what an Island does with them.

## Questions and answers

- *Author:* "the eventually sells is it sells before the round cap". The first version gave each ship 10,000 rounds.
