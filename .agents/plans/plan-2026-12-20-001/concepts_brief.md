# Admiralty conformance checks and a reference Admiralty

* **Author:** btwLLeo
* **Date:** 2026-12-20

## Overview

The conformance crate (`src/conformance`) already tests a team's Chart with
`conformance::all::<MyChart>()`. This feature adds the same for the Admiralty, the referee that runs
the rounds, relays mail between Ships and ends the game.

The suite supplies everything except the Admiralty itself: a stub Chart whose Treasure and legal
actions it controls, scripted Ships (some of them hostile), the game parameters, a seed and a turn
mode. The team's Admiralty plays one whole game and returns the `Outcome` and a game record
(Protocol 12.4). The suite then checks what each Ship received and what the Admiralty returned.

What the suite checks: the game starts with `Welcome`, rounds run in order, bad input is refused
without stopping the game, mail is relayed with the correct sender, the game ends with exactly one
`GameOver` per Ship, the Admiralty neither panics nor hangs, and two runs with the same inputs give
the same result.

A small reference Admiralty, private to the crate, shows that every check can be passed.

The Cartographer, and testing a team's Ship or Chart, are out of scope for now.

Seven independent reviewers read this concept against the Protocol text and the code. Their
findings are merged below.

## Analysis

### 1. The trait cannot be written until the map type is decided (all seven reviewers)

`Welcome` carries the map by value. `AdmiraltyToShip<T>` and `AdmiraltyChannelManager<T>` therefore
need a concrete `T: Map + Clone + PartialEq + Send`
(`messages/src/messages/message_types/ship_messages.rs:131,145`,
`messages/src/api/admiralty/admirality_definitions.rs:248`). `Chart::map()` returns `&impl Map`,
which cannot be cloned into `Welcome` (`conformance/src/chart/chart_trait.rs:51`). The only concrete
type is `Chart::ChartMap` with `concrete_map()`, behind the opt-in `concrete_map` feature, and even
that type lacks the `Clone + PartialEq + Send` bounds.

There are two ways out:

* **Tie `T` to the Chart's map:** the trait requires `C: Chart<ChartMap = M>` with
  `M: Map + Clone + PartialEq + Send`, and the Admiralty suite needs the `concrete_map` feature.
  Cargo features are additive across the workspace, so turning it on for one crate makes every
  team's Chart define `ChartMap`.
* **Fix `T = geometry::DefaultMap`:** the Admiralty copies the Chart's map into a `DefaultMap`, which
  already derives `Clone` and `PartialEq` (`geometry/src/map.rs:108-109`). No feature is needed, but
  every Admiralty pays for a copy and every Ship sees a `DefaultMap`.

Whatever is chosen becomes part of every team's Admiralty, so it is decided first and reported to
the Working Group (WG).

### 2. The Admiralty must receive a built Chart, not build one (5 reviewers)

*Superseded by the author's decision: the Admiralty calls `C::generate` itself, and the stub Chart
derives its script from the seed. See Key Decisions.*

The Chart's only constructor is `generate(seed, &params)`. If the Admiralty called it, the suite
could only script the stub Chart through a static or thread-local variable. That breaks when
`cargo test` runs tests in parallel and the Admiralty calls the Chart from another thread. The
Admiralty therefore receives a ready Chart value. It still receives the seed separately, because it
needs the seed for the conflict-order permutation (Protocol 13.2) and the game record
(Protocol 12.4). `Params` comes from `chart.params()`, so there is no second copy that could
disagree.

### 3. Some "bad input" checks test the messages crate, not the Admiralty (6 reviewers)

`receive_from_ship` already throws away submissions for another round and late submissions before
the Admiralty sees them. It only writes a `WARN` line (`messages/src/api/admiralty/admirality_api.rs:248-281`).
`send_to_ship(RoundOpen)` already empties a Ship's queue. So no Admiralty that uses this API can reply
`RoundError::WrongRound`. Protocol 7.3 says such submissions are "discarded", Protocol 11.1 lists
`WrongRound` as a rejection, and the code follows 7.3.

Each check only asserts what the Admiralty itself decides:

| Hostile input | What a Ship should observe |
|---|---|
| Wrong round, or late | The round plays as `Hold`: `RoundResult` with `rejected == None`, and nothing in the record |
| Stale or forged token, right round | `rejected == Some(Rejection::RoundError)`. Only the Admiralty checks tokens, and `TurnToken::new(u64)` is public, so a scripted Ship can forge one |
| Too many letters, Clues or characters | `rejected == Some(Rejection::MailRefused)`, judged as `ShipToAdmiralty::check_letters()` does, using `MAX_LETTERS`, `MAX_CLUES` and `MAX_CHARACTERS` |
| Action the stub Chart refuses | The stub's own `Rejection` |
| Ship thread dies (drops its endpoints) | The game still reaches `GameOver` for the others |

`views::Rejection::MailRefused` and `RoundError` carry no data (`views/src/rejections.rs:76,79`),
although Protocol 11.1 gives them sub-enums. So the suite can check the kind of rejection but not
which limit was broken.

### 4. The harness must catch hangs as well as panics (all seven reviewers)

A Ship's `receive_from_admiralty` blocks until the Admiralty's endpoint is dropped
(`messages/src/api/ship/ship_definitions.rs:49-58`). An Admiralty that deadlocks would therefore hang
`cargo test` with no message, which is worse than a panic. The harness:

* takes the `AdmiraltyChannelManager` by value, so its endpoints close when the Admiralty returns;
* runs the Admiralty on its own thread and waits with a time limit worked out from
  `round_cap × deadline` plus a margin. A panic (`join` returns `Err`) and a timeout are two
  separately named failures. A hung thread is leaked, which is acceptable in a test;
* lets each scripted Ship read until `NonExistent`, then checks that the last message was its only
  `GameOver`. This check needs no waiting and no timing.

Because every scenario runs through this harness, "never panics" is checked in one place, not as a
module of its own.

### 5. Wall-clock deadlines against determinism and suite speed (6 reviewers)

Deadlines are measured with `Instant`. A submission sent near the deadline can land on either side
(`admirality_definitions.rs:53-56`). A scripted Ship that answers near the deadline makes the record
differ between runs and makes CI flaky. The fix is to give scripted Ships only two timing classes:
**on time** (answers the moment `RoundOpen` arrives) and **silent** (never answers that round, or
answers only after the round's result). Use a generous deadline (200 ms to 1 s) and a small
`round_cap` (3 to 10). Agree a time budget for the whole suite (for example under 10 s), keeping in
mind that a silent Ship costs one deadline per round, and six times that in Sequential mode.

The determinism check runs only with on-time and silent Ships. It compares the record and the
`Outcome` of two runs of the same Admiralty. It never compares a team's result with the reference
Admiralty's.

### 6. The game record has no type yet (all seven reviewers)

Protocol 12.4 lists what the record holds (generation seed, parameters, turn mode, accepted
submissions with their rounds) but gives no type. A `Submit` cannot be stored whole, because it holds
a `TurnToken`, and tokens are not deterministic anyway. The proposal is a `#[non_exhaustive]`
`GameRecord` in the conformance crate, next to the trait, as the `Chart` trait already lives there:

* seed, params, turn mode;
* accepted submissions as `(Round, ShipId, Action, Vec<Letter>)`, ordered by the conflict order
  (Protocol 13.2), not by arrival. Letters are included because a delivered letter can change the
  Chart through `learn`, so a replay needs them;
* a hand-written `Debug` that hides the seed, because Protocol 12.2 says the generation seed must
  never be logged.

Still open: whether a timed-out Ship's implied `Hold` is recorded (Protocol 7.2 says "recorded as
playing Hold", Protocol 12.4 lists only accepted submissions). A record type is a shared Protocol type,
so the WG should eventually own it in `shared` or `messages`. Until then it is provisional.

### 7. A spy stub Chart checks more than determinism (inventive and comprehension lenses)

Two identical runs prove the record is stable, not that it is right. An Admiralty that validates all
six submissions before applying any (forbidden by Protocol 7.2 and 8.1), or that uses the wrong
conflict order, is just as deterministic. If the stub Chart records the order of its `validate`,
`apply`, `advance_round` and `learn` calls, one run can also check that:

* every `apply` directly follows its `validate` (Protocol 7.2);
* each round's actions follow the conflict order, which stays provisional until the WG fixes the
  algorithm (Protocol 13.2 gives only an example);
* replaying the record's submissions into a fresh stub gives the same `Outcome`.

### 8. The stub Chart costs more than it looks (4 reviewers)

`Chart` has about 13 methods. `ShipView` and `SpectatorView` hold `Box<dyn KeyedSource>`, and no
public `KeyedSource` implementation exists outside test code (`views/tests/common/mod.rs`). The stub
needs a small `BTreeMap`-backed `KeyedSource`, a `DefaultMap`, a fixed Treasure, and a short list of
legal actions. For example: `Hold` and `Declare` are always legal, and one other action is legal only
in a fixed case, so that a refusal can be triggered on purpose.

### 9. Structure and naming (5 reviewers)

`lib.rs` does `pub use chart::*`, so `all`, `round`, `params`, `map` and `outcome` already sit at the
crate root. The Admiralty suite therefore lives only at `conformance::admiralty::all::<A>()`, and
the existing names stay as they are. The layout mirrors `chart/`:

* `admiralty/admiralty_trait.rs` and `admiralty/record.rs`;
* `admiralty/conformance/`, with one module per property (welcome, rounds, rejections, mail,
  game_over, determinism);
* the harness, stub Chart and scripted Ships in the shared helpers.

Every scenario runs in both turn modes through one runner. Each check cites its section as
`**Protocol x.y**`, and states the reading the suite chose where the Protocol is unclear.

The stub Chart, scripted Ships and reference Admiralty stay `pub(crate)` or `#[cfg(test)]`.
Otherwise teams will copy the reference and it becomes the unofficial standard, bugs included. The
crate's `deny(missing_docs, clippy::pedantic)` also makes every public item costly to maintain.

A passing reference only shows that the checks *can* pass. To show that they catch faults, also run
two or three deliberately broken Admiralties, each of which must fail: one with no `Welcome`, one
that sends two `GameOver`s, one that panics.

### 10. Failures must be readable (comprehension and codebase lenses)

Follow the Chart suite: `generate_reported` prints a `[conformance]` line with the seed and params
(`chart/conformance/helpers.rs:40-51`), and `Observed::assert_same` names the first field that
differs. For the Admiralty, each failure prints:

* the scenario name, seed, params and mode;
* which scripted Ship and its behaviour (for example `StaleToken`);
* the expected message and the actual one;
* the last few messages each Ship sent and received.

### 11. Channels, Cartographer and logging (several reviewers)

* **Channel capacity:** a message sent to a full channel is dropped (Protocol 13.4). A Ship that
  never reads its inbox can make a correct Admiralty lose that Ship's only `GameOver`. Honest
  scripted Ships therefore drain their inbox on their own thread, and the "exactly one `GameOver`"
  check does not apply to a Ship that never reads.
* **Cartographer:** `generate_all_channel_managers` always makes a Cartographer endpoint. The suite
  drops it on purpose, which also tests "the Cartographer is optional" (Protocol 10.2).
* **Logging:** the suite never calls `logging::init`, since there is one global subscriber per process.
  The reference Admiralty may use `GameScope`, `RoundScope` and `relayed`, which adds `logging` as a
  dependency. It must not log messages again, since the channel managers already do. A
  thread-scoped capture of log events (`tracing::subscriber::with_default`, as
  `logging/src/tests.rs` does) could later check that the seed and mode are never logged. That would
  make the suite depend on `tracing`, so it is deferred.

### 12. Protocol defects to report to the Working Group

The Protocol says it contains deliberate defects and that working around them silently is the
worst response. The checks depend on these points:

1. Protocol 7.3 discards wrong-round submissions, while 11.1 lists `RoundError::WrongRound`, and the
   code follows 7.3.
2. Protocol 7.2 says "replying Rejected", but no such message exists: a refusal travels in
   `RoundResult.rejected`.
3. `Rejection::MailRefused` and `RoundError` carry no data in `views`, but have sub-enums in 11.1.
4. Protocol 9.1 says mail delivery is "not guaranteed". A check can only assert that a letter which
   arrives has the right `from` and `round`, not that it arrives.
5. Protocol 9.1 says "256 characters" without saying whether that means `char`s or bytes. It also
   says a submission whose mail is too large "is rejected" without saying whether the action is lost
   too.
6. Protocol 7.1 does not say whether a Ship that sinks in round R gets that round's `RoundResult`
   before `GameOver { Sunk }`. Protocol 13.2 stops processing on a correct declaration, but does not
   say whether the other Ships still get a `RoundResult` for that round.
7. Protocol 13.2 gives an example permutation but no algorithm.
8. Protocol 12.4 names a game record with no type, and does not say whether timed-out `Hold`s count
   as accepted.
9. Protocol 13.4 (a full channel drops the message) conflicts with "every Ship receives exactly one
   `GameOver`" (Protocol 7.1).
10. `Welcome` needs a concrete, cloneable map, which `Chart::map()` cannot provide (section 1 above).

### Ideal final result

The suite controls time (only on-time and silent Ships), the world (a spy stub Chart) and termination
(a watchdog). The team's Admiralty then becomes a plain function from a Chart, channels, a mode and a
seed to an `Outcome` and a record. One run checks message order, rejections, mail, endings,
validate-then-apply adjacency and replayability. A second run checks determinism.

## Goals vs. Non-Goals

* **In-Scope Goals:**
  * An `Admiralty` trait in the conformance crate with one entry point, which takes a built Chart,
    the channel manager by value, the turn mode and the seed, and returns `Outcome` and
    `GameRecord`.
  * A `GameRecord` type (provisional, pending the WG).
  * A harness: Admiralty on its own thread with a watchdog, scripted Ships with two timing classes,
    a stub Chart, and the Cartographer endpoint dropped.
  * Checks, each in its own module and run in both modes: welcome, rounds, rejections, mail,
    game over, determinism. "Never panics" and "never hangs" are enforced by the harness.
  * A minimal reference Admiralty that passes, and a few broken Admiralties that must fail.
  * Exposed as `conformance::admiralty::all::<A>()`.
  * A list of Protocol defects sent to the WG.
* **Out-of-Scope Non-Goals:**
  * The Cartographer and its commands (Pause, Resume, Step, ExpireTurn, SetDeadline, Dump), and
    `extend_deadlines` timing.
  * Testing a team's Ship or Chart.
  * Checking the `tracing` log output.
  * Behaviour owned by the `messages` crate (discarding late and wrong-round submissions, draining
    queues), which belongs in that crate's own tests.
  * A complete public Admiralty that teams can reuse.

## Alternatives Weighed

* **The Admiralty receives an already built Chart.** Recommended by reviewers, rejected by author:
  the Admiralty gives the `Params` to the Chart through `C::generate`. The reviewers' concern
  (scripting the stub through global state) is avoided by deriving the stub's script from the seed.
* **Return the `tracing` log instead of a record.** Rejected by author: the logging crate uses one
  global subscriber per process, and Protocol 12.4 requires the record whether or not logging is on.
* **Check that a wrong-round submission is rejected.** Recommended against by reviewers: the
  `messages` crate discards it before the Admiralty sees it, so no Admiralty could pass.
* **Check that every letter is delivered.** Recommended against by reviewers: Protocol 9.1 says
  delivery is not guaranteed.
* **One full game with every check at once.** Recommended against by reviewers: a failure could not
  be traced to one behaviour. Separate small scenarios, ordered from basic to complex, are used
  instead.
* **Compare the team's record with the reference Admiralty's.** Recommended against by reviewers:
  it would make the reference the specification. Determinism compares two runs of the same
  Admiralty.
* **A public, full-featured reference Admiralty.** Recommended against by reviewers: teams would copy
  it and it would become the unofficial standard. It stays minimal and private.
* **Name the entry point `conformance::all`.** Recommended against by reviewers: it collides with the
  Chart suite's existing export.

## Key Decisions & Staging for Next Steps

Decided during ideation:

* The Admiralty is the only component under test. The suite supplies the Chart type, the Ships, the
  seed and the mode.
* The Admiralty returns `Outcome` and a game record, not the log.
* The Cartographer is out of scope for this stage.
* `Welcome` carries a `geometry::DefaultMap` for now; the Admiralty copies the Chart's map into it.
  No `concrete_map` feature is needed. To be revisited with the WG.
* The Admiralty gives the `Params` to the Chart: it calls `C::generate(seed, &params)` itself.
  `Params::default()` is the starting point. This reverses section 2's recommendation; the stub
  Chart is then scripted as a pure function of the seed (Treasure, legal actions), which the suite
  can compute too, so no global state is needed.
* Timed-out `Hold`s appear in the game record.
* Messages follow the order in which actions are finalized (the conflict order). The exact sequence
  for sinking and declaration is detailed later.
* Accepted as proposed: the harness with watchdog, two timing classes, the spy stub Chart checks,
  `conformance::admiralty::all`, a private reference Admiralty plus broken Admiralties, the dropped
  Cartographer endpoint, and the reference Admiralty using `logging`.

* The suite chooses the `Params` and hands them to the Admiralty, which passes them to `generate`.
  The suite's defaults are built from `Params::default()` with the `with_*` builders
  (`shared/src/params.rs:80-143`), lowered so a scenario with a silent Ship stays short: for
  example `with_round_cap(5)` and `with_round_deadline_ms(200)`. The tester can pass their own
  `Params` when calling the checks, e.g. `admiralty::all::<A>()` with the defaults and a second
  entry point taking `Params`. Since `Params` is `#[non_exhaustive]`, the `with_*` builders are the
  only way to set each field.

Still to decide when drafting:

1. Limits on tester-supplied `Params`. A round cap too small for a scenario (a declaration or a
   sinking needs a few rounds) or a deadline too short for an on-time Ship to answer would make the
   checks fail for the wrong reason. The suite should refuse such values with a clear message,
   documented under `# Panics`, rather than run a check that cannot pass.
