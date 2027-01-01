# Admiralty conformance suite

*   **Author:** btwLLeo
*   **Status:** Proposed
*   **Date:** 2026-12-20

--------------------------------------------------------------------------------

## Overview

The conformance crate (`src/conformance`) lets a team check its component against the Protocol
before integration. Today it covers only the Chart: a team calls `conformance::all::<MyChart>()`
from a `#[test]`. This design adds the same for the Admiralty, the referee that opens rounds, asks
the Chart to validate and apply actions, relays mail between Ships, and ends the game.

The suite provides everything around the Admiralty: a stub Chart type, six scripted Ships, the seed,
the turn mode and the game parameters. The team's Admiralty plays one whole game and returns the
`Outcome` and a game record (Protocol 12.4). The suite then checks what every Ship received, what
the stub Chart was asked to do, and what the Admiralty returned.

## The Problem

Six groups write Ships, one writes the Chart, and the Admiralty is the only component that talks to
all of them. An Admiralty bug therefore shows up as a failure in someone else's component: a Ship
that waits forever because it never got `GameOver`, a Ship whose letters arrive with the wrong sender,
a game that stops because one Ship sent nonsense. Today the first time an Admiralty meets other
groups' code is at integration, which is where the Protocol warns its defects surface.

The suite solves this by replacing every other component with one the suite controls. A Ship
written by the suite knows exactly what it sent and what it should receive back; a Chart written by
the suite knows which actions are legal and where the Treasure is. If a check fails, the fault is in
the Admiralty, not in another group's code.

## Goals

*   A team can test its Admiralty from one `#[test]`, with `conformance::admiralty::all::<A>()`, and
    can pass its own `Params` through a second entry point.
*   The default run finishes quickly: the suite's default `Params` lower the round cap and the
    deadline below `Params::default()` (200 rounds, 500 ms), so that a scenario with a Ship that
    never answers costs a few seconds, not 100.
*   The suite checks, in both turn modes:
    *   **game start**: every Ship receives `Welcome` before its first `RoundOpen` (Protocol 5.2);
    *   **rounds**: each afloat Ship gets one `RoundOpen` per round and then a `RoundResult` for the
        same round; a Ship that misses the deadline plays `Hold` (Protocol 7.1, 7.2);
    *   **bad input**: a stale or forged token, too much mail, and an action the Chart refuses are
        rejected, and the game still reaches `GameOver` (Protocol 9.1, 11);
    *   **mail**: a delivered letter carries the sender's real identity and the round it was sent in
        (Protocol 9.1);
    *   **game end**: every Ship receives exactly one `GameOver`, and nothing after it (Protocol 7.1);
    *   **Chart use**: every `apply` directly follows its `validate` (Protocol 7.2, 8.1);
    *   **determinism**: two runs with the same inputs return the same record and `Outcome`, and
        replaying the record into a fresh Chart reproduces that `Outcome` (Protocol 12.4).
*   An Admiralty that panics or hangs fails with a named message; it never freezes `cargo test`.
*   A failure names the scenario, seed, `Params`, mode, the scripted Ship involved, and the expected
    and actual messages, so the team can reproduce it.
*   The checks are shown to work both ways: a minimal reference Admiralty inside the crate passes
    them, and a few deliberately broken Admiralties fail them.
*   Every Protocol point the suite had to interpret is written down in the check's doc comment and
    reported to the Working Group (WG).

## Non-Goals

*   The Cartographer and its commands (Pause, Resume, Step, ExpireTurn, SetDeadline, Dump). The suite
    drops the Cartographer endpoint; the Admiralty must work without one (Protocol 10.2).
*   Testing a team's Ship or Chart against the Admiralty.
*   Checking the `tracing` log. The suite never installs a log subscriber.
*   Behaviour owned by the `messages` crate: discarding late and wrong-round submissions and draining
    queues before `RoundOpen`. That belongs in the `messages` crate's own tests.
*   A complete reference Admiralty that teams can reuse. The reference is private to the crate.
*   Fixing the Protocol's conflict order (Protocol 13.2). The suite checks it only once the WG has
    fixed the algorithm.

## Open Questions

*   **Game record type**: Protocol 12.4 gives no type. The suite defines a provisional one until the
    WG adopts it.

## Critical User Journeys (CUJs)

### CUJ 1: A team checks its Admiralty

*   **Given**: a team has a type `MyAdmiralty` implementing the suite's `Admiralty` trait.
*   **When**: it runs a `#[test]` that calls `conformance::admiralty::all::<MyAdmiralty>()`.
*   **Then**: the suite plays its scenarios in both turn modes with its default `Params` and returns
    normally if every check holds. Otherwise the test panics at the first failing check, with a
    message naming the check, its Protocol section, the scenario, and the expected and actual
    messages.

### CUJ 2: A team checks its Admiralty with its own parameters

*   **Given**: a team wants a longer deadline, for example because its CI machine is slow.
*   **When**: it calls the entry point that takes `Params`, built with
    `Params::default().with_round_deadline_ms(1000)`.
*   **Then**: the suite runs the same checks with those `Params`. If they are below the suite's
    minimum, the call panics at once and says which value is too small.

### CUJ 3: An Admiralty hangs or panics

*   **Given**: an Admiralty that blocks forever waiting for a Ship that has stopped, or that panics on
    a forged token.
*   **When**: the suite runs it.
*   **Then**: the test fails within a bounded time with "the Admiralty did not finish" or "the
    Admiralty panicked: …", naming the scenario. `cargo test` does not freeze.

### CUJ 4: The conformance group changes a check

*   **Given**: the WG settles a Protocol point that a check depends on.
*   **When**: the conformance group updates the check.
*   **Then**: the crate's own tests confirm that the reference Admiralty still passes and each broken
    Admiralty still fails.

## Technical Plan (Architecture)

### Pieces and who owns them

```text
            suite (conformance::admiralty)                       team
 ┌───────────────────────────────────────────────────┐   ┌────────────────────┐
 │ check fn ──► harness::run::<A, StubChart<S>>(…)   │   │                    │
 │                │                                  │   │  A: Admiralty      │
 │                │ generate_all_channel_managers    │   │                    │
 │                │   ├─ AdmiraltyChannelManager ────┼──►│  play::<C>(seed,   │
 │                │   ├─ 6 × ShipChannelManager      │   │    params, mode,   │
 │                │   │     └─► 6 scripted Ship      │   │    channels)       │
 │                │   │          threads (S::script) │   │   │                │
 │                │   └─ CartographerChannelManager  │   │   ├─ C::generate ──┼─► StubChart<S>
 │                │        (dropped at once)         │   │   │  validate/apply│   (suite code,
 │                │                                  │   │   │  advance_round │    built inside
 │                ▼                                  │   │   ▼                │    the Admiralty)
 │  watchdog: wait for (Outcome, GameRecord)         │◄──┼── returns          │
 │  or panic or timeout; join the Ship threads,      │   └────────────────────┘
 │  collect each Ship's transcript                   │
 │                ▼                                  │
 │  assertions over transcripts, Outcome, record     │
 └───────────────────────────────────────────────────┘
```

### The `Admiralty` trait

One associated function, no state before the game:

```rust
pub trait Admiralty {
    /// Plays one whole game and returns how it ended.
    fn play<C: Chart>(
        seed: Seed,
        params: Params,
        mode: TurnMode,
        channels: AdmiraltyChannelManager<DefaultMap>,
    ) -> Result<(Outcome, GameRecord), GenError>;
}
```

*   **`C: Chart` is a type parameter of the function**, so the suite chooses the Chart (option A:
    `StubChart<S>`, one marker type `S` per scenario) and the team's Admiralty builds it with
    `C::generate(seed, &params)`. The `Err` case lets an Admiralty report a failed generation without
    panicking; the stub never fails.
*   **`channels` is taken by value.** When `play` returns, the Admiralty's endpoints are dropped, each
    scripted Ship's blocking `receive_from_admiralty` returns `NonExistent`, and the Ship thread ends.
    This is what lets the suite check "nothing after `GameOver`" without waiting on a timer.
*   **The map in `Welcome` is a `DefaultMap`**, built from the Chart's map with
    `DefaultMap::try_new(map.radius(), disc of cells with their terrain)`
    (`geometry/src/map.rs:229`). The suite gives a helper for this, `welcome_map(&impl Map)`, so
    teams do not each write it.
*   `play` runs on a thread the suite spawns, so everything passed in is `Send`; the Chart itself is
    created inside that thread and needs no `Send` bound.

### The game record

Protocol 12.4 lists what the record holds; this is the suite's provisional type until the WG
adopts one:

```rust
#[non_exhaustive]
#[derive(Clone, PartialEq, Eq)]
pub struct GameRecord {
    pub seed: Seed,
    pub params: Params,
    pub mode: TurnMode,
    pub turns: Vec<Turn>,
}

#[non_exhaustive]
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Turn {
    pub round: Round,
    pub ship: ShipId,
    pub action: Action,
    pub letters: Vec<Letter>,
}
```

*   **One `Turn` per afloat Ship per round**, in the order the actions were finalized. A Ship that
    missed the deadline, or whose submission was rejected, is recorded as `Hold` with no letters, as
    the decision says. No token is stored: tokens are not deterministic.
*   `GameRecord` has a hand-written `Debug` that prints `seed: <hidden>`, because Protocol 12.2 says
    the generation seed must never be logged.
*   Both types are `#[non_exhaustive]`, so they come with constructors (`GameRecord::new(seed, params,
    mode)`, `Turn::new(...)`) and `GameRecord::push(turn)`; fields can be added later without breaking
    teams.

### The stub Chart and its scenarios

`StubChart<S: Scenario>` implements `Chart`. `S` is a zero-sized marker type, one per scenario, and
`Scenario` (crate-private) fixes:

*   **the rules** the stub applies, as a small table: for each `Action` kind, refuse it with a given
    `Rejection` or accept it, and what accepting does (`Declare` ends the game with this Ship as
    winner, `Bombard` sinks its target, everything else changes nothing);
*   **the six Ship scripts** (below).

The rest of the stub is shared by every scenario: an all-`Clear` `DefaultMap` of
`params.archipelago_radius`, Ships on their corners, `view_for` and `spectator_view` built from a
small crate-private `BTreeMap`-backed `KeyedSource`, `outcome()` from the state, and `round()` from a
counter `advance_round` increments.

**Validate-then-apply check without global state.** The stub counts its `validate` calls. Each
`ValidatedAction` carries the counter value at the moment it was minted. `apply` compares it with the
current counter, and on a mismatch (another `validate` came in between, Protocol 7.2) panics with
"stub Chart: apply was not directly after its validate (Protocol 7.2)". The panic happens on the
Admiralty's thread, so the watchdog reports it as a named failure. The stub documents this under
`# Panics`.

### Scripted Ships

Each scripted Ship runs on its own thread with its `ShipChannelManager<DefaultMap>`, reads every
message until `NonExistent`, and returns its **transcript**: the list of messages it received and the
submissions it sent. Its script is one of a few behaviours:

| Script | What it does each round |
|---|---|
| `OnTime(plan)` | Answers `RoundOpen` at once with the next action of `plan`, the right round and the token it was given |
| `Silent` | Never answers. Costs one deadline per round |
| `StaleToken` | Answers with the right round and the token from the previous round |
| `ForgedToken` | Answers with the right round and `TurnToken::new(x)` for an `x` it was not given |
| `TooMuchMail` | Answers with `MAX_LETTERS + 1` letters (and variants over `MAX_CLUES`, `MAX_CHARACTERS`) |
| `Mailer(to)` | Answers on time and sends one letter to Ship `to` with a known text |
| `Dead` | Drops its endpoints before `Welcome` |

Ships answer either immediately or never; none answers near the deadline. This keeps every run
reproducible regardless of machine load. Every Ship except `Dead` keeps reading its inbox, so no
channel fills up (Protocol 13.4).

### The harness

`run::<A, C>(seed, params, mode)`:

1.  builds the channels with `generate_all_channel_managers::<DefaultMap>(capacity)` and drops the
    Cartographer manager (Protocol 10.2: the Cartographer is optional);
2.  starts the six Ship threads from `C`'s scenario scripts;
3.  starts the Admiralty thread, which calls `A::play::<C>(...)` and sends the result back on a
    standard library channel;
4.  waits with `recv_timeout(budget)`, where `budget = round_cap × round_deadline_ms × factor +
    margin` (the factor covers Sequential mode, where each Ship has its own deadline). A timeout
    fails as "the Admiralty did not finish within …"; a disconnected channel (the thread ended
    without sending) means a panic, and joining the thread gives its message;
5.  joins the Ship threads and returns the result, the six transcripts, and the inputs.

Before each run it prints one line to standard error, as the Chart suite's `generate_reported`
does: `[conformance] admiralty <scenario> seed=… mode=… params=…`. A hung Admiralty thread is
leaked; that is acceptable in a test process.

### Checks

One module per property, each asserting only its own property (as in `chart/conformance/`). Each
check is a public function a team can call alone, runs in both turn modes, and cites its Protocol
section:

| Module | Scenario(s) | Asserts |
|---|---|---|
| `welcome` | all `OnTime` | Each Ship's first message is `Welcome` with its own `ShipId`, the full roster, the given `Params`, and a map equal to the Chart's (5.2) |
| `rounds` | `OnTime` plus one `Silent` | For each round: one `RoundOpen` per afloat Ship, then one `RoundResult` with the same round; the `Silent` Ship's turn is `Hold` in the record (7.1, 7.2) |
| `rejections` | `StaleToken`, `ForgedToken`, `TooMuchMail`, a refused action | The Ship's `RoundResult` carries `RoundError`, `MailRefused`, or the stub's `Rejection`; its record turn is `Hold`; the game reaches `GameOver` (9.1, 11) |
| `mail` | `Mailer(to)` | A letter that is delivered has `from` = the sender's `ShipId` and `round` = the round it was sent in; no letter reaches a Ship other than `to` (9.1). Delivery itself is not required |
| `game_over` | round cap, a `Declare`, a `Bombard` that sinks, a `Dead` Ship | Every Ship that was not `Dead` receives exactly one `GameOver`, as its last message, with the expected reason; the returned `Outcome` matches the stub's (7.1) |
| `chart_use` | every scenario | No run triggers the stub's validate-then-apply panic (7.2, 8.1) |
| `determinism` | `Post`, `Treasure` | Two runs with the same seed, `Params` and mode return equal `Outcome` and `GameRecord`, and the record's seed, `Params` and mode equal the inputs; replaying the record into a fresh stub Chart gives the returned `Outcome` (12.4) |

"Never panics" and "never hangs" are not modules: every check runs through the harness, which fails
on either.

`all::<A>()` runs every check with the suite's default `Params`; `all_with::<A>(params)` runs them
with the tester's. Both are reached only as `conformance::admiralty::…`, because the crate root
already exports the Chart suite's `all`.

### Default and minimum `Params`

The defaults are `Params::default()` with `with_round_cap(5)` and `with_round_deadline_ms(200)`. A
scenario with a `Silent` Ship then waits about 1 s. `all_with` refuses `Params` whose round cap is
below what the longest scenario needs, or whose deadline is too short for an `OnTime` Ship to answer,
with a panic naming the value, documented under `# Panics`. The exact minimums are fixed in the
Detailed Implementation.

### Proving the checks

Inside the crate, behind `#[cfg(test)]`:

*   a **reference Admiralty**, the smallest one that passes every check, in both modes;
*   **broken Admiralties**, each expected to fail one check: one that sends no `Welcome`, one that
    sends `GameOver` twice, one that batches all `validate` calls before any `apply`, one that panics on
    a forged token, and one that never returns.

The crate's own tests run `all` against the reference and assert that each broken one fails, with
`std::panic::catch_unwind` around the call.

## Alternatives Considered

### Alternative A: The suite builds the Chart and hands it to the Admiralty

*   **Pros**: the suite can configure the stub directly; the Admiralty needs no `generate` call.
*   **Cons**: the Admiralty no longer chooses the `Params` given to the Chart, unlike a real game.
*   **Reason for Rejection**: Rejected by author: the Admiralty gives the `Params` to the Chart
    through `C::generate`. The reviewers' worry (configuring a stub through global state) is
    avoided by choosing the scenario through the stub's type.

### Alternative B: Tie the `Welcome` map to `Chart::ChartMap`

*   **Pros**: no copy; Ships see the Chart's own map type.
*   **Cons**: needs the `concrete_map` feature, and Cargo turns features on for the whole workspace,
    so every team's Chart would have to define `ChartMap`, with extra `Clone + PartialEq + Send` bounds.
*   **Reason for Rejection**: Rejected by author: use `geometry::DefaultMap` for now, copied from the
    Chart's map with `DefaultMap::try_new`. To be revisited with the WG.

### Alternative C: The seed encodes the scenario

*   **Pros**: one stub type.
*   **Cons**: the seed also drives the Admiralty's conflict order, so changing it changes the scenario
    and the determinism check is no longer about one scenario; reproduction lines carry seeds with
    hidden meaning.
*   **Reason for Rejection**: Rejected by author: a marker type per scenario keeps the seed free.

### Alternative D: One stub with fixed rules; scenarios are only Ship scripts

*   **Pros**: the least stub code.
*   **Cons**: every check must fit the same rule table; changing the table for one check changes
    every scenario.
*   **Reason for Rejection**: Rejected by author: a marker type per scenario lets each scenario set
    its own rules.

### Alternative E: Return the `tracing` log instead of a record

*   **Pros**: Protocol 12 describes the log in detail.
*   **Cons**: the logging crate has one global subscriber per process, and tests run in parallel
    threads, so one game's log cannot be captured alone; components must not depend on `tracing`.
*   **Reason for Rejection**: Rejected by author: the Admiralty returns a game record, which Protocol
    12.4 requires whether or not logging is on.

### Alternative F: Every game uses `Params::default()`

*   **Pros**: no parameter handling in the suite.
*   **Cons**: 200 rounds of 500 ms; one scenario with a Ship that never answers takes about 100 s.
*   **Reason for Rejection**: Rejected by author: the suite uses lower defaults built with the
    `with_*` builders, and the tester can pass their own `Params`.

### Alternative G: Check that a wrong-round submission is rejected

*   **Pros**: Protocol 11.1 lists `RoundError::WrongRound`.
*   **Cons**: the `messages` crate discards such submissions before the Admiralty sees them
    (Protocol 7.3), so no Admiralty using it could pass.
*   **Reason for Rejection**: the check asserts that the round plays as `Hold` instead, and the
    contradiction is reported to the WG.

### Alternative H: Check that every letter is delivered

*   **Pros**: catches an Admiralty that drops mail.
*   **Cons**: Protocol 9.1 says delivery is not guaranteed; the check would enforce more than the
    Protocol.
*   **Reason for Rejection**: the check only asserts that a delivered letter is stamped correctly and
    reaches only its addressee.

### Alternative I: One full game that checks everything at once

*   **Pros**: one run, less harness.
*   **Cons**: a failure cannot be traced to one behaviour.
*   **Reason for Rejection**: small scenarios, one module per property, as the Chart suite does.

### Alternative J: Compare the team's record with the reference Admiralty's

*   **Pros**: catches differences in conflict order.
*   **Cons**: makes the reference the specification, while the conflict order is not fixed yet
    (Protocol 13.2).
*   **Reason for Rejection**: determinism compares two runs of the same Admiralty.

### Alternative K: A public, complete reference Admiralty

*   **Pros**: teams could start from it.
*   **Cons**: teams would copy it, and its choices would become the standard without the WG; every
    public item must also meet `deny(missing_docs, clippy::pedantic)`.
*   **Reason for Rejection**: the reference is minimal and `#[cfg(test)]`.

### Alternative L: Catch panics with `catch_unwind` around `play`

*   **Pros**: no extra thread.
*   **Cons**: cannot stop an Admiralty that hangs, and needs `UnwindSafe` bounds on team types.
*   **Reason for Rejection**: the Admiralty runs on its own thread with a watchdog.

### Alternative M: A `RoundResult` before the `GameOver` of the round that ends a Ship's game

*   **Pros**: every round a Ship played gets a result.
*   **Cons**: the Admiralty must hold `GameOver`s back, which is not the order in which actions are
    finalized.
*   **Reason for Rejection**: Rejected by author: a Ship receives `GameOver` directly after the
    `apply` that ends its game, with no `RoundResult` for that round.

--------------------------------------------------------------------------------

## Non-Functional Requirements

*   **Run time**: with the default `Params` (round cap 5, deadline 200 ms) the whole suite, both
    modes, runs in a few seconds; the only waits are the `Silent` Ship's deadlines.
*   **Reliability**: no assertion depends on how fast a thread runs. Ships answer at once or never;
    the watchdog limit is several times the longest legitimate game.
*   **Rollout**: everything is new and under `conformance::admiralty`; the Chart suite's exports and
    behaviour do not change, so existing team tests keep compiling.

--------------------------------------------------------------------------------

## Detailed Implementation Plan

All paths are under `src/conformance/`. Items marked *crate-private* are `pub(crate)`; items
marked *public* carry doc comments that say what they guarantee, as the crate's
`#![deny(missing_docs)]` requires.

### Fixed values

| Name | Value | Why |
|---|---|---|
| default `Params` | `Params::default().with_round_cap(5).with_round_deadline_ms(200)` | A `Silent` Ship costs 1 s per game |
| `MIN_ROUND_CAP` | 3 | `Treasure` declares in round 2, `Broadside` needs a round after the sinking, `StaleToken` needs a round 1 token to replay in round 2 |
| `MIN_DEADLINE_MS` | 50 | Time for an on-time Ship's thread to be scheduled on a loaded machine |
| minimum `archipelago_radius` | 1 | The six corners must be distinct cells |
| channel capacity | 8 | At most `Welcome` + 2 messages per round queue for a Ship that drains its inbox |
| watchdog limit | `(round_cap + 1) × round_deadline_ms × 6 + 2000` ms | In Sequential mode each of 6 Ships has its own deadline; 2 s margin |

### Scenarios

Each is a zero-sized marker type implementing `Scenario`. Ships are numbered 0 to 5; a Ship not
listed plays `OnTime(Hold every round)`.

| Scenario | Scripts | Rule changes from the default table |
|---|---|---|
| `Calm` | — | — |
| `Stragglers` | Ship 4 `Dead`, Ship 5 `Silent` | — |
| `Hostile` | Ship 0 `OnTime(Move to its own corner)`, Ship 1 `StaleToken`, Ship 2 `ForgedToken`, Ship 3 `TooManyLetters`, Ship 4 `TooManyClues`, Ship 5 `TooManyCharacters` | — |
| `Post` | Ship 0 `Mailer(to Ship 1)` every round | — |
| `Treasure` | Ship 3 plays `Hold` in round 1, `Declare` in round 2 | — |
| `Broadside` | Ship 0 plays `Bombard { target: Ship 1 }` in round 1, then `Hold` | — |

Default rule table: `Hold` → accept; `Move` → reject with `Rejection::NotANeighbour`; `Declare` →
accept, and the declaring Ship wins; `Bombard` → accept, and the target sinks; every other action →
reject with `Rejection::NotMoored`.

### Target Files to Create/Modify

#### 1. `Cargo.toml` (Not modified)

*   **Type / Scope**: build configuration.
*   **Proposed Changes**: none. Everything the suite needs (`messages`, `geometry`, `shared`,
    `views`, `rand`) is already a dependency. Rejected by author: adding `logging` as a
    dev-dependency for the reference Admiralty, which therefore does not log.

#### 2. `src/lib.rs` (Modify)

*   **Type / Scope**: crate root.
*   **Proposed Changes**: add `pub mod admiralty;`. Do not glob-re-export it: the root already exports
    the Chart suite's `all`. Update the crate doc to list both suites.

#### 3. `src/admiralty/mod.rs` (Create content; the file exists and is empty)

*   **Type / Scope**: module root, public.
*   **Proposed Changes**: module doc explaining how a team uses the suite (a `#[test]` calling
    `conformance::admiralty::all::<MyAdmiralty>()`), what the suite supplies, and what the Admiralty
    must return. Declares `mod admiralty_trait; mod record; mod conformance;` and
    `#[cfg(test)] mod tests;`. Re-exports `Admiralty`, `welcome_map`, `GameRecord`, `Turn`, and
    everything `conformance` exports.

#### 4. `src/admiralty/admiralty_trait.rs` (Create)

*   **Type / Scope**: public API.
*   **Proposed Changes**:
    *   `pub trait Admiralty { fn play<C: Chart>(seed: Seed, params: Params, mode: TurnMode, channels:
        AdmiraltyChannelManager<DefaultMap>) -> Result<(Outcome, GameRecord), GenError>; }`. The doc
        comment states the obligations the suite checks, each with its Protocol section, including
        "send `GameOver` to a Ship directly after the `apply` that sinks it, or that ends the game by
        a correct declaration; no `RoundResult` for that round" and "return only when every Ship has
        had its `GameOver` or has disconnected".
    *   `pub fn welcome_map(map: &impl Map) -> DefaultMap`: builds the map for `Welcome` with
        `DefaultMap::try_new(map.radius(), cells of the disc with their terrain)`. `# Panics` if
        `map` reports no terrain for a cell inside its own radius, or `try_new` rejects its radius,
        both of which mean `map` breaks the `Map` contract.

#### 5. `src/admiralty/record.rs` (Create)

*   **Type / Scope**: public API.
*   **Proposed Changes**: `GameRecord { seed, params, mode, turns: Vec<Turn> }` and
    `Turn { round, ship, action, letters: Vec<Letter> }`, both `#[non_exhaustive]`,
    `#[derive(Clone, PartialEq, Eq)]`. `Turn` also derives `Debug`; `GameRecord` has a hand-written
    `Debug` printing `seed: <hidden>`. Constructors `GameRecord::new(seed, params, mode)`,
    `Turn::new(round, ship, action, letters)` and `GameRecord::push(&mut self, turn)`. The doc says
    the type is provisional until the WG adopts one (Protocol 12.4), and that `turns` holds one entry
    per afloat Ship per round, in finalized order, with `Hold` and no letters for a missed deadline or
    a rejected submission.

#### 6. `src/admiralty/conformance/mod.rs` (Create)

*   **Type / Scope**: module root, public re-exports.
*   **Proposed Changes**: the same conventions doc as `chart/conformance/mod.rs` (one owner per
    property, cite the spec), plus: every check runs in both turn modes; no assertion depends on
    timing. Declares the check modules and `helpers`, re-exports `all`, `all_with`,
    `default_params`, and each check function.

#### 7. `src/admiralty/conformance/all.rs` (Create)

*   **Type / Scope**: public entry points.
*   **Proposed Changes**:
    *   `pub fn default_params() -> Params` (values above).
    *   `pub fn all<A: Admiralty>()`: `all_with::<A>(default_params())`.
    *   `pub fn all_with<A: Admiralty>(params: Params)`: checks `params` against the minimums, then
        runs, in order from basic to composite: `welcome`, `rounds`, `rejections`, `mail`,
        `game_over`, `chart_use`, `determinism`. `# Panics` when `params` is below a minimum (naming
        the field and the minimum) or when a check fails.
    *   Doc example of a team's `#[test]`.

#### 8. `src/admiralty/conformance/helpers/mod.rs` (Create)

*   **Type / Scope**: crate-private shared helpers.
*   **Proposed Changes**: declares `harness`, `stub_chart`, `ships`, `scenarios`; shared assertion
    helpers used by more than one check, e.g. `messages_of(transcript)` and
    `fail(run, ship, expected, actual)`, which panics with the scenario, seed, mode, `Params`, the
    Ship and its script, the expectation, the actual message, and the Ship's last five received
    messages.

#### 9. `src/admiralty/conformance/helpers/harness.rs` (Create)

*   **Type / Scope**: crate-private.
*   **Proposed Changes**: `run<A: Admiralty, S: Scenario>(seed, params, mode) -> Run`, following the
    five steps in the Technical Plan. `Run` holds the inputs, the scenario name,
    `Result<(Outcome, GameRecord), GenError>`, and six `Transcript`s (indexed by `ShipId`). Prints
    the `[conformance] admiralty …` line before starting. On timeout, panics "the Admiralty did not
    finish within N ms"; on an Admiralty panic, panics "the Admiralty panicked: <message>"; both
    include the scenario line. The seed for each run comes from `rand`, as in the Chart suite.

#### 10. `src/admiralty/conformance/helpers/stub_chart.rs` (Create)

*   **Type / Scope**: crate-private.
*   **Proposed Changes**:
    *   `trait Scenario: 'static { const NAME: &'static str; fn script(ship: ShipId) -> Script;
        fn rule(action: &Action) -> Rule { default table } }` and
        `enum Rule { Accept, Reject(Rejection), Win, Sink }`.
    *   `struct StubChart<S>`: `params`, `seed`, an all-`Clear` `DefaultMap` of radius
        `params.archipelago_radius`, each Ship's corner, sunk rounds, the winner, the round counter
        (starts at 1), the validate counter, `PhantomData<S>`.
    *   `impl<S: Scenario> Chart for StubChart<S>`: `generate` never fails; `validate` increments the
        counter, applies `S::rule`, rejects actions of a sunk Ship with `Rejection::TargetHasSunk`,
        and returns `ValidatedAction { ship, action, minted: counter }`; `apply` panics with the
        Protocol 7.2 message if `minted != counter`, then applies the rule; `advance_round`
        increments the round and returns no reports; `outcome` returns `Declared { winner, treasure:
        winner's cell }` after a `Win`, `AllSunk` when all six are sunk, `RoundCap` once the round
        counter passes `round_cap`, each `ranking` sorted by ascending `ShipId` with
        `full_clues: 0`; `view_for` and `spectator_view` built from `KeyedMap`; `learn` does nothing;
        `weather_seed` returns the seed; `map`, `params`, `round`, `is_sunken` return the state.
        `# Panics` documented on `apply`.
    *   `struct KeyedMap<K, V>(BTreeMap<K, V>)` implementing `views::KeyedSource`, with `iter` in key
        order (as `KeyedSource` requires) and `get` panicking on a missing key (documented).

#### 11. `src/admiralty/conformance/helpers/ships.rs` (Create)

*   **Type / Scope**: crate-private.
*   **Proposed Changes**:
    *   `enum Script { OnTime(fn(Round) -> Action), Silent, StaleToken, ForgedToken, TooManyLetters,
        TooManyClues, TooManyCharacters, Mailer(ShipId), Dead }`.
    *   `struct Transcript { received: Vec<AdmiraltyToShip<DefaultMap>>, sent: Vec<(Round, Action)> }`.
    *   `fn sail(script, channels: ShipChannelManager<DefaultMap>) -> Transcript`: loops on
        `receive_from_admiralty` until `NonExistent`, records each message, and answers each
        `RoundOpen` as the script says. `StaleToken` answers round 1 on time and later rounds with the
        previous round's token; `ForgedToken` uses `TurnToken::new(token + 1)`; the three mail scripts
        send `MAX_LETTERS + 1` letters, one letter with `MAX_CLUES + 1` Clues, or one letter of
        `MAX_CHARACTERS + 1` ASCII characters (over the limit in both `char`s and bytes); `Mailer`
        sends one letter per round with text `"r<round> from <ship>"`; `Dead` returns before reading.

#### 12. `src/admiralty/conformance/helpers/scenarios.rs` (Create)

*   **Type / Scope**: crate-private.
*   **Proposed Changes**: the six marker types of the Scenarios table and their `Scenario`
    implementations.

#### 13. `src/admiralty/conformance/welcome.rs` (Create)

*   **Type / Scope**: public check `pub fn welcome<A: Admiralty>(params: Params)`.
*   **Proposed Changes**: runs `Calm` in both modes; for each Ship asserts the first message is
    `Welcome` with its own `ShipId`, the six-Ship roster, `params`, and a map equal to the stub's,
    and that no `RoundOpen` came before it (**Protocol 5.2**).

#### 14. `src/admiralty/conformance/rounds.rs` (Create)

*   **Type / Scope**: public check `rounds`.
*   **Proposed Changes**: runs `Calm` and `Stragglers` in both modes; for every Ship except the `Dead`
    one, asserts that rounds 1 to `round_cap` each bring exactly one `RoundOpen` then one
    `RoundResult` with the same round, in increasing order, and that `RoundOpen.deadline_ms` equals
    `params.round_deadline_ms`; asserts the record has one `Turn` per Ship per round and that the
    `Silent` and `Dead` Ships' turns are `Hold` (**Protocol 7.1, 7.2**).

#### 15. `src/admiralty/conformance/rejections.rs` (Create)

*   **Type / Scope**: public check `rejections`.
*   **Proposed Changes**: runs `Hostile` in both modes; asserts each `RoundResult` carries
    `Some(NotANeighbour)` for Ship 0, `Some(RoundError)` for Ships 1 (from round 2) and 2, and
    `Some(MailRefused)` for Ships 3 to 5; their record turns are `Hold` with no letters; every Ship
    still receives `GameOver { reason: RoundCap }` (**Protocol 9.1, 11.1, 11.2**). The doc notes that
    wrong-round submissions are not checked here (Protocol 7.3 against 11.1).

#### 16. `src/admiralty/conformance/mail.rs` (Create)

*   **Type / Scope**: public check `mail`.
*   **Proposed Changes**: runs `Post` in both modes; asserts every `Delivered` in Ship 1's
    `RoundResult` inboxes has `from == ShipId(0)`, `round` equal to the `RoundResult`'s round, and
    the text sent in that round; asserts no other Ship receives any `Delivered`; the record's turns
    for Ship 0 carry the letters it sent (**Protocol 9.1, 12.4**). Delivery is not required.

#### 17. `src/admiralty/conformance/game_over.rs` (Create)

*   **Type / Scope**: public check `game_over`.
*   **Proposed Changes**: for every Ship except a `Dead` one, asserts exactly one `GameOver`, as the
    last message received, and (**Protocol 7.1**):
    *   `Calm`: reason `RoundCap`, round `round_cap`, `outcome == Some(RoundCap {..})` equal to the
        returned `Outcome`;
    *   `Treasure`: every Ship's last message is `GameOver { round: 2, reason: Declared }` and no Ship
        receives a `RoundResult(2)`; the message before it is `RoundOpen(2)` or, for a Ship whose
        turn had not come yet in Sequential mode, `RoundResult(1)`; returned `Outcome` is
        `Declared { winner: ShipId(3), .. }`;
    *   `Broadside`: Ship 1's last message is `GameOver { round: 1, reason: Sunk, outcome: None }`
        and it receives no `RoundResult(1)`; the message before it is `RoundOpen(1)` or, in
        Sequential mode when its turn had not come, `Welcome`; the others play on and end with
        `RoundCap`;
    *   `Stragglers`: the five live Ships end with `RoundCap` despite the `Dead` Ship.

#### 18. `src/admiralty/conformance/chart_use.rs` (Create)

*   **Type / Scope**: public check `chart_use`.
*   **Proposed Changes**: runs `Calm` and `Hostile` in both modes and asserts each returned `Ok`. The
    property is enforced by the stub's `apply` panic; this module owns it, documents it, and cites
    **Protocol 7.2, 8.1**.

#### 19. `src/admiralty/conformance/determinism.rs` (Create)

*   **Type / Scope**: public check `determinism`.
*   **Proposed Changes**:
    *   **Same inputs, same result**: runs `Post` twice with one seed per mode; asserts equal
        `Outcome` and `GameRecord`, and that the record's `seed`, `params` and `mode` equal the
        inputs. On mismatch, names the first differing `Turn`.
    *   **The record replays the game**: for the returned records of `Post` and `Treasure`, builds a
        fresh `StubChart<S>` with `generate(record.seed, &record.params)` and, in record order,
        calls `validate` then `apply` for each `Turn` (all must validate), calls `learn` for its
        letters' Clues, and calls `advance_round` whenever the next `Turn`'s round is higher and after
        the last one, unless the game has already ended. Asserts the stub's `outcome()` equals the
        `Outcome` the Admiralty returned. A record that leaves out a turn, or orders turns
        differently from how they were applied, fails here (**Protocol 12.4**).

#### 20. `src/admiralty/tests/mod.rs` (Create, `#[cfg(test)]`)

*   **Type / Scope**: the crate's own tests.
*   **Proposed Changes**: `#[test] reference_conforms`: `all::<Reference>()`. One `#[test]` per broken
    Admiralty asserting `std::panic::catch_unwind(|| all_with::<Broken>(params)).is_err()`, using the
    minimum `Params` so the hanging one fails fast. A unit test for `welcome_map` (a map round-trips),
    and one for `KeyedMap` iteration order.

#### 21. `src/admiralty/tests/reference.rs` (Create, `#[cfg(test)]`)

*   **Type / Scope**: test-only reference Admiralty.
*   **Proposed Changes**: the smallest `Admiralty` that passes:
    *   send `Welcome` to every Ship;
    *   per round, take Ships in a conflict order that rotates `ShipId` order by one each round
        (a placeholder until the WG fixes Protocol 13.2, marked as such);
    *   Simultaneous: send every `RoundOpen`, then read submissions in that order; Sequential: send
        one `RoundOpen`, read, process, then the next Ship;
    *   per submission: check the token against the one issued (`RoundError` otherwise),
        `check_letters` (`MailRefused`), then `validate` and `apply` back to back;
    *   after each `apply`, send `GameOver { Sunk }` to any newly sunk Ship, and on a `Declared`
        outcome send `GameOver { Declared }` to every afloat Ship and stop;
    *   after the round, `advance_round`, deliver letters (calling `learn` for their Clues), send each
        afloat Ship its `RoundResult`, and on `RoundCap` send `GameOver { RoundCap }`;
    *   tokens from `rand`; no logging (the crate does not depend on `logging`).

#### 22. `src/admiralty/tests/broken.rs` (Create, `#[cfg(test)]`)

*   **Type / Scope**: test-only broken Admiralties.
*   **Proposed Changes**: thin wrappers over the reference that each break one rule: `NoWelcome`,
    `DoubleGameOver`, `BatchValidate` (all `validate` before any `apply`), `PanicsOnForgedToken`,
    `NeverReturns`.

#### 23. `.agents/plans/plan-2026-12-20-002/plan.md` and `result.md` (Create)

*   **Type / Scope**: repository workflow (AGENTS.md).
*   **Proposed Changes**: `plan.md` points to this design before code is written; `result.md` lists
    the changes, the validation run, and the questions and answers of this conversation.

### Verification Plan

*   **Compilation/Build**: `cargo check --workspace --all-targets`, and with `--all-features`.
*   **Unit Tests**: `cargo test -p ap-2026-common-code-conformance` (reference passes, each broken
    Admiralty fails), plus `cargo test --workspace --all-targets`.
*   **Static Analysis & Linting**: `cargo fmt --all -- --check`;
    `cargo clippy --workspace --all-targets -- -W clippy::pedantic -D warnings`.
*   **Docs**: `RUSTDOCFLAGS=-D warnings cargo doc --workspace --no-deps --all-features` and
    `cargo test --workspace --doc --all-features`.
*   **Run time**: the conformance crate's tests finish in under 30 s on a laptop, the hanging broken
    Admiralty included.

*Drafted with EGM*
