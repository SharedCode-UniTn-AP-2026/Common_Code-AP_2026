# Stage 6: Comprehension Test

* **Target:** `admiralty_conformance.md` — FeatureRange 1–417, DetailedRange 418–709
* **Reviewer:** `egm-comprehension`, read the target only (no Protocol, no source, no standard)
* **Date:** 2026-12-20

## Paraphrase: Feature Specification (lines 1-417)

**What this proposes.** The `conformance` crate can already test a team's Chart. This design adds a
second suite, `conformance::admiralty`, that tests a team's Admiralty. The Admiralty is the referee:
it opens rounds, asks the Chart to validate and apply actions, relays mail between Ships, and ends
the game. A team writes one `#[test]` that calls `conformance::admiralty::all::<MyAdmiralty>()`. To
use its own `Params`, it calls `all_with::<MyAdmiralty>(params)` instead.

The suite replaces every other component with one it controls:

- a stub Chart, `StubChart<S>`, where `S` is a zero-sized marker type for each scenario that sets the
  rule table and the six Ship scripts;
- six scripted Ships, each on its own thread, that record everything they receive and send;
- no Cartographer: its endpoint is dropped.

The Admiralty implements one function, `play::<C: Chart>(seed, params, mode, channels)`. It builds
the Chart itself with `C::generate` and plays one whole game. It returns an `Outcome` plus a
provisional `GameRecord`, which holds the seed, params, mode and one `Turn` per afloat Ship per
round, with no tokens.

A harness runs `play` on its own thread behind a watchdog, so a hang or panic becomes a named
failure. It then joins the Ship threads, which end when the Admiralty's channels are dropped, and
collects their transcripts. One module per property then checks the results:

- `welcome`: each Ship gets `Welcome` first.
- `rounds`: each round brings a `RoundOpen` then a `RoundResult`, and a missed deadline plays `Hold`.
- `rejections`: stale or forged tokens, too much mail and refused actions are rejected.
- `mail`: a delivered letter is stamped with the real sender and its round.
- `game_over`: each Ship gets exactly one `GameOver`, as its last message.
- `chart_use`: every `apply` comes directly after its `validate`. The stub enforces this by panicking
  on a counter mismatch.
- `determinism`: two runs give equal results, and replaying the record into a fresh stub gives the
  same `Outcome`.

The suite's default `Params` are smaller (round cap 5, 200 ms deadline) so that it runs fast. A
private reference Admiralty and several deliberately broken ones show that the checks pass and fail
when they should.

**How the existing system works, per this document.** A separate `messages` crate provides channel
managers for the Admiralty, the Ships and the Cartographer. It already throws away late and
wrong-round submissions. There are two turn modes:

- Simultaneous: everyone gets `RoundOpen`, and then submissions are processed in a conflict order.
- Sequential: each Ship gets its own `RoundOpen` and its own deadline.

The Protocol defines the message order, the limits on letters (`MAX_LETTERS`, `MAX_CLUES`,
`MAX_CHARACTERS`), and a game record (12.4) whose type is not specified. It says the seed must never
be logged (12.2), and it has not yet fixed the conflict order (13.2).

## Paraphrase: Detailed Implementation (lines 418-709)

**Fixed values:**

- Default `Params`: round cap 5, deadline 200 ms.
- Minimums: round cap 3, deadline 50 ms, radius 1.
- Channel capacity: 8.
- Watchdog limit: `(cap+1) × deadline × 6 + 2000` ms.

**Six scenarios:**

- `Calm`: all Ships play `Hold`.
- `Stragglers`: one `Dead` Ship and one `Silent` Ship.
- `Hostile`: a refused `Move`, a stale token, a forged token, and three ways of sending too much mail.
- `Post`: Ship 0 mails Ship 1.
- `Treasure`: Ship 3 declares in round 2.
- `Broadside`: Ship 0 sinks Ship 1 in round 1.

They all use one default rule table, and no scenario overrides it.

**Files:**

- `lib.rs`: adds `pub mod admiralty`.
- `admiralty/mod.rs`: module doc and re-exports.
- `admiralty_trait.rs`: the `Admiralty` trait and `welcome_map`.
- `record.rs`: `GameRecord` and `Turn`, with a `Debug` that hides the seed.
- `conformance/mod.rs` and `all.rs`: `default_params`, `all`, `all_with` (which checks the
  minimums), and the public check functions.
- `helpers/`:
  - `harness.rs`: `run<A, S>`, which takes a random seed, prints a stderr line, and runs the watchdog.
  - `stub_chart.rs`: the `Scenario` trait, `Rule`, `StubChart` with a validate counter, and a
    `BTreeMap`-backed `KeyedMap`.
  - `ships.rs`: `Script`, `Transcript` and the `sail` loop.
  - `scenarios.rs`: the six marker types.
- Seven check modules, each with exact assertions.
- `tests/`: the reference Admiralty (rotating conflict order, token check, then `check_letters`, then
  `validate`/`apply`, and `GameOver` sent right after the ending apply), five broken wrappers, and
  `catch_unwind` tests.
- Workflow files `plan.md` and `result.md`, and the cargo verification commands.

## Findings

1. **Major — Seed: logging and reproduction contradict each other** (lines 54, 196-197, 259-260,
   529, 541). `GameRecord`'s `Debug` hides the seed because "Protocol 12.2 says the generation seed
   must never be logged", yet the harness prints `seed=…` to stderr before every run and `fail()`
   includes it. The seed comes from `rand` and no entry point accepts one, so the Goal "names the …
   seed … so the team can reproduce it" cannot be met. *Fix:* say whether harness output is exempt
   from 12.2 and why; add a seeded entry point (e.g. `all_with_seed`, or an env var) or drop the
   reproduction claim.
2. **Major — Record contents for the round that ends the game are undefined** (line 193; lines
   627-634, 651-657). In `Treasure` the game stops at Ship 3's `apply` in round 2; in `Broadside`,
   Ship 1 may sink before its own turn in Sequential mode. It is not stated whether Ships whose
   submissions were never processed get a `Turn` (`Hold`) or none. The replay and the record equality
   depend on it. *Fix:* state the rule (e.g. "only processed submissions are recorded; the record
   stops at the ending apply") in the `record.rs` doc.
3. **Major — Mail check is stricter in the Detailed plan than in the Feature spec** (lines 47, 274 vs
   615-617). The spec requires "the round it was sent in" and says delivery is not guaranteed; the plan
   asserts `round` equals the carrying `RoundResult`'s round, forbidding late delivery. *Fix:* compare
   against the round encoded in the text, or state and cite that letters are only delivered in the
   round they were sent.
4. **Major — `chart_use` scenarios disagree** (line 276 "every scenario" vs line 640 "`Calm` and
   `Hostile`"). A stub panic during another check is reported under that check, so `chart_use` does
   not really own the property. *Fix:* align the two sections.
5. **Major — "Option A" collides with Alternative A** (line 154 vs line 308). *Fix:* drop the "option
   A" label or name the chosen design distinctly.
6. **Major — The Reliability NFR overstates timing independence** (lines 240, 411 vs 430). An `OnTime`
   Ship must answer within the deadline (minimum 50 ms) or its turn becomes `Hold`, breaking
   `Treasure`, `Broadside`, `determinism` and mail. *Fix:* "assertions assume an on-time Ship's thread
   is scheduled within the deadline; minimums are set so this holds on a loaded machine".
7. **Major — Broken-Admiralty tests cannot show which check fails** (lines 299-304, 662-663). They
   only assert `catch_unwind(...).is_err()`. `BatchValidate` already panics in `welcome` (through the
   stub) and never reaches `chart_use`; `NoWelcome` could fail for an unrelated reason. Deleting the
   targeted check would not make any test fail, so CUJ 4 is weaker than stated. *Fix:* call the
   specific check and/or assert on the panic message.
8. **Major — The Protocol and project types are not linked or defined** (throughout). No path to the
   Protocol; undefined: `Seed`, `Params`, `TurnMode`, `Outcome` and its variants (`Declared`,
   `AllSunk`, `RoundCap`, `ranking`, `full_clues`), `GenError`, `ValidatedAction` (stub's associated
   type?), `Rejection`, `RoundError`, `MailRefused`, `Letter`, `Delivered`, inboxes, Clues,
   `check_letters`, `KeyedSource`, `learn`, `weather_seed`, `view_for`, `spectator_view`, the two
   modes. *Fix:* a short glossary (term, crate path, meaning) and a link to the Protocol.
9. **Major — `GameOver` and `RoundResult` fields are never described** (lines 609, 625-634). Checks
   assert on `GameOver { round, reason, outcome }` (`None` for `Sunk`, `Some` for `RoundCap`) and a
   `RoundResult` with `Some(RoundError)` and inboxes. *Fix:* a short table of Admiralty-to-Ship
   messages and the asserted fields.
10. **Nit — Goal "rounds" contradicts Alternative M** (line 43 vs 397-403, 627-632): the ending round
    has no `RoundResult`. *Fix:* add "except the round in which the Ship's game ends".
11. **Nit — Script names differ** (line 236 `TooMuchMail` vs 444, 570). *Fix:* use the Detailed names.
12. **Nit — Harness signature differs** (line 246 `run::<A, C>` vs 536 `run<A: Admiralty, S:
    Scenario>`). *Fix:* one signature.
13. **Nit — `rounds` scenarios differ** (line 272 vs 597, which also has a `Dead` Ship). *Fix:* mention
    the `Dead` Ship in the Feature table.
14. **Nit — The `Dead` Ship's status is unclear** (lines 238, 601): afloat or not, does it still get
    `RoundOpen`, how send errors are handled, whether a deadline is waited for it; the run-time estimate
    ignores it in Sequential mode. *Fix:* state the expected Admiralty behaviour.
15. **Nit — "as the decision says"** (line 194) cites nothing. *Fix:* cite or delete.
16. **Nit — "The reviewers' worry"** (line 313) and **"the questions and answers of this
    conversation"** (line 695) refer to outside context. *Fix:* rephrase.
17. **Nit — `Rejection::TargetHasSunk` used for "actions of a sunk Ship"** (line 554): the name
    suggests a sunk target; bombarding an already-sunk target is not covered. *Fix:* confirm the
    variant and say how it applies.
18. **Nit — Ship 0 "`Move` to its own corner"** (line 444): every `Move` is refused anyway. *Fix:*
    "any `Move`", or explain.
19. **Nit — Minimums appear only in the Detailed range** (line 290 vs 431); line 663 uses "minimum
    `Params`" without saying how it is built. *Fix:* mention the radius minimum in the spec; name a
    helper (e.g. `min_params()`).
20. **Nit — Reporting to the WG has no deliverable** (line 58). *Fix:* add a list of interpreted
    points (record type, 7.3 vs 11.1, `GameOver` without `RoundResult`, mail round), e.g. in
    `result.md`.
21. **Nit — Order of `learn` and `advance_round` differs** (line 654 vs 680): the replay calls `learn`
    per `Turn` before `advance_round`; the reference calls `advance_round` first, then `learn` during
    delivery. Harmless with the no-op stub, but the replay contract is ambiguous. *Fix:* state the
    order in the record doc.

*Not verified:* Protocol section numbers, type names and `geometry/src/map.rs:229`, since the reader
had only the target.
