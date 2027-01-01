# Feature concept: Admiralty conformance checks and a reference Admiralty

Repository: a Rust workspace (UniTn Advanced Programming 2026). Several student groups each write one
component of a game: six Ships hunt a Treasure on a hex map, refereed by an Admiralty, with a Chart
holding the game world. The shared rules are in the Protocol document (text copy: protocol.txt in this
folder; it states that it contains deliberate defects). The group writing this feature owns only the
crate `src/conformance`, which already defines the `Chart` trait and a conformance suite for it
(`src/conformance/src/chart/`), run by teams as `conformance::all::<MyChart>()` from a `#[test]`.

## Anchored hypothesis

The conformance crate defines an `Admiralty` trait. The suite supplies a stub Chart (implementing the
crate's own `Chart` trait, with a Treasure and legality the suite controls), scripted Ships (some
deliberately hostile) on the Ship side of the `messages` crate's channels, `Params`, a seed and a
`TurnMode`. A team's Admiralty plays a whole game and returns the `Outcome` plus a game record
(Protocol 12.4: generation seed, params, turn mode, accepted submissions with their rounds), not the
`tracing` log (the `logging` crate uses one global subscriber per process, and components must not
depend on `tracing`).

Checks the suite runs against a team's Admiralty:
- game start: every Ship receives `Welcome` before its first `RoundOpen` (Protocol 5.2);
- rounds: one `RoundOpen` per afloat Ship per round, then a `RoundResult` for the same round;
  missed deadlines count as `Hold` (Protocol 7.1, 7.2);
- bad input (wrong round, stale token, too much mail, illegal action) is rejected and the game
  continues to `GameOver` (Protocol 11);
- mail is relayed with the sender stamped by the Admiralty (Protocol 9.1);
- the game ends correctly: every Ship receives exactly one `GameOver` and nothing afterwards
  (round cap, correct declaration, sinking) (Protocol 7.1);
- the Admiralty never panics;
- determinism: the same inputs give the same game record and outcome.

A reference Admiralty inside the conformance crate proves the checks can pass.

Out of scope for now: the Cartographer (no Cartographer trait exists), checking a team's Ship or Chart.

## Relevant code (read-only context; only src/conformance may change)
- src/conformance/src/chart/ (Chart trait and its conformance suite, the pattern to follow)
- src/messages/src/api/admiralty/admirality_definitions.rs (Admiralty channel API, deadlines, Pause/ExpireTurn)
- src/messages/src/api/channel_manager_generator.rs (generate_all_channel_managers)
- src/messages/src/messages/message_types/ship_messages.rs (Welcome, RoundOpen, Submit, RoundResult, GameOver)
- src/logging/src/lib.rs (logging API; GameScope/RoundScope for the Admiralty)
- src/shiptrait/src/ship_trait.rs
