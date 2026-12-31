# Plan: conformance suite for `Island`

Teams call `conformance::island::all::<MyIsland>()` from a `#[test]`, as they do for `Chart`.

Sources: **Protocol 8.2** and **13.5**, **Main 4.1**, **4.2**, **10.1** and **10.5**, and the docs of the `Island` trait.

## Design

- `island/probe.rs`: `Probe` wraps an Island, calls it as a Chart would, and checks every answer against what it
  remembers of the game. Each property is asserted once, in the `Probe` method that makes the call.
- `island/mod.rs`: `all` and the scenarios that drive a `Probe`. Only `all` is public.
- On failure the init data and the latest calls are printed.
- `tests/island.rs`: legal Islands must pass; Islands with one planted bug each must fail with the right message.

## Checks

- Berths: `is_moored` follows `moor` and `leave_berth`; an empty Island never answers `NoBerth`.
- Clues: same kind as the original and never tighter, on every cell of the map; `NothingMore` and
  `has_more_to_offer` turn exactly when the original is given.
- Waits: a quoted wait drops by one each round, is never changed, is honoured, and restarts after leaving.
- Every Island sells before the round cap, to each of the six ships.
- Services: `NotImplemented` always or never; histories are true, ascending, and leave out the requester.
- Same init and calls give the same answers; read-only methods change nothing.
- Broken preconditions do not panic.

## Left open, because a legal Island could fail

Prices, number of berths, refusals, strength of weakened clues, whether optional services exist.
