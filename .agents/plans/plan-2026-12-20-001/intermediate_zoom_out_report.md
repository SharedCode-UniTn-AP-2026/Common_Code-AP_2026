# Stage 8: Intermediate Zoom Out

* **Target:** `admiralty_conformance.md` (full file, unchanged since Stage 5)
* **Context:** `protocol.txt`, `concepts_brief.md`, `zoom_out_report.md`, `comprehension_report.md`,
  `critic_report.md`
* **Reviewer:** `egm-zoom-out` (zoom-out standard). Ran.
* **Date:** 2026-12-20

**Verdict:** no Blockers, 9 Major, 8 Nits. The main risk: if the Stage 6 and 7 fixes are applied as
written, the document grows by about five new sections or mechanisms. Most of them become
unnecessary after four simplifications: ZO-M1 (one stub), ZO-M4 (drop the replay), N1 (fixed seeds)
and N2 (count applies).

## Part 1: Stage 5 findings, current status

* **ZO-M1 (Major) holds.** The generic `StubChart<S>` / `Scenario` layer is still speculative (every
  Scenarios row is "—"). Several Stage 6/7 findings come from it; fix it first.
* **ZO-M2 (Major) holds.** `chart_trait.rs:15-16,56-57`: `ChartMap` and `concrete_map` under
  `concrete_map`; the stub breaks `--all-features`.
* **ZO-M3 (Major) holds, narrowed.** Timed-out Holds in the record are supported by Protocol 7.2
  ("recorded as playing Hold") and by the author's decision; so is Alternative M. Still unsupported:
  recording *rejected* submissions as Hold (critic M7; Protocol 11.1 only says the round "proceeds as
  though" Hold). Over-specified: the Sequential "message before it" clauses in item 17. Drop them.
* **ZO-M4 (Major) holds.** Drop the replay (A1).
* **ZO-N1 to ZO-N6 hold.** ZO-N3 confirmed: `mod helpers` is private
  (`chart/conformance/mod.rs:19`) while `ALL_SHIPS` and `generate_reported` are `pub` inside it
  (`helpers.rs:15,45`); making the module `pub(crate)` suffices.
* **ZO-N7 weaker.** `receive_from_ship` returns as soon as a valid submission arrives
  (`admirality_api.rs:61-85`); only an Admiralty that sleeps on purpose pays the full deadline. One
  sentence on the worst case suffices.
* **IC-1** rejected (A2). **IC-2** valid, solved by N1 rather than a new entry point. **IC-3, IC-4**
  rejected (A6). **IC-5** holds, solved by deletion (N1). **IC note** (do not join after a timeout)
  holds (A7).

## Part 2: Audit of the Stage 6 and 7 fixes

* **A1 (Major). Critic M9 "define the replay", Stage 6 #2 and #21 conflict with ZO-M4.** Defining the
  replay's `advance_round`/`learn` order specifies a second Admiralty loop, and the no-op stub cannot
  see a missing Hold anyway. *Direction:* drop the replay; keep "two runs equal". #21 and M9's replay
  part disappear; #2 becomes one sentence in the `record.rs` doc; only move `Post`/`Treasure` into the
  Technical Plan.
* **A2 (Major). Critic M2's poisoned flag and IC-1's call log add speculative state** for a
  hypothetical Admiralty that wraps Chart calls in `catch_unwind` (Protocol 11.2 is about Ship input,
  not Chart calls). *Direction:* reject both; keep ZO-N1 (document the limit); fix 7.2 vs 8.2 with N2.
* **A3 (Major). Critic M5 (WG section) and B1 (Risks, 9 entries) would add a third and fourth list**
  of open points (with Open Questions and the brief's §12). *Direction:* one list: extend Open
  Questions into the WG list, or point to the brief's §12 (also ZO-N5, Stage 6 #20). If the standard
  requires Risks, about 4 entries: leaked hung thread; `OnTime` scheduling; provisional record and map;
  Chart panic silenced by `catch_unwind`. "Stub drift", "seed printed" and "Ship joins hanging" vanish
  after ZO-M1, N1 and A7.
* **A4 (Major). Critic M6 and M7 conflict with ZO-M3 if applied first.** *Direction:* apply ZO-M3 as
  narrowed; M6 becomes one clause in the `rounds` Goal plus an Open Questions entry; M7 becomes
  deleting "or whose submission was rejected" or a WG point. No new subsection.
* **A5 (Major). Stage 6 #8 (glossary of ~25 terms) and #9 (message-field table) restate the
  Protocol** for readers who already use these types. *Direction:* reject; add one Protocol link, the
  crate paths (`shared`, `views`, `messages::harness_prelude`) once in the Overview, and cite
  Protocol 7.1 where `GameOver`/`RoundResult` fields are asserted.
* **A6 (Major). IC-3 (cached runs), IC-4 (heartbeat watchdog) and critic M4's "environment too slow"
  detector are premature.** Only `Stragglers` waits (about 1 s per mode). *Direction:* reject; give the
  watchdog factor as the number already in Fixed values; state the scheduling assumption in one
  sentence.
* **A7 (Nit). Critic M3: minimal form only.** Skip joining after a timeout; otherwise collect
  transcripts within the same budget. No new named failure: "did not finish" covers it.
* **A8. Other dispositions.**
  * Critic M12: lift the outcome-per-reason assertions (already in item 17) into the Checks table;
    defer the all-sunk scenario (the last Ship cannot sink under the current rules; needs a new rule).
  * Critic M11: accept (one assertion), but it needs N3.
  * Stage 6 #7: accept calling the targeted check (e.g. `catch_unwind(|| chart_use::<BatchValidate>(p))`);
    reject asserting panic text.
  * Stage 6 #4 with ZO-N1: `chart_use` claims "every scenario" in the doc only; item 18 drops its runs.
  * Critic nit "Ship dies mid-game": reject; `Dead` covers the disconnect path.
  * Critic nit "assert Clues unchanged": reject; `Mailer` sends no Clues.

## Part 3: New findings

* **N1 (Major). Fixed seed per scenario instead of `rand`; derive `Debug` normally.** *Where:* item 9;
  "The game record" `seed: <hidden>`. The stub ignores the seed apart from the weather seed and no
  check asserts the conflict order, so a random seed adds no coverage and breaks reproduction. Fixed
  seeds meet IC-2, critic M8 and Stage 6 #1 with no new entry point. Protocol 12.2 governs a
  component's game logs, not suite diagnostics: delete the hand-written `Debug` and say so in one line.
* **N2 (Major). Count `apply` calls, not `validate` calls.** *Where:* "Validate-then-apply check
  without global state"; item 10. Protocol 8.2 allows speculative `validate`. Stamp each
  `ValidatedAction` with the number of applies so far and panic if it changed before its `apply`: this
  is exactly Protocol 8.1's staleness concern, still catches `BatchValidate`, same size, no flag or log.
  Report the 7.2 vs 8.2 wording to the WG in one line.
* **N3 (Major). The stub breaks Protocol 5.2.** *Where:* item 10, "`weather_seed` returns the seed".
  The weather seed must not be the generation seed; with the stub as written, M11 cannot tell a
  correct Admiralty from one that leaks it. *Direction:* derive it (e.g. `!seed`).
* **N4 (Major). Stage 6 #3 points the wrong way.** Protocol 9.1: "A message sent in round R arrives
  with the results of round R". Item 16's strict check follows the Protocol. *Direction:* keep it;
  cite 9.1 in the Checks row and item 16.
* **N5 (Nit).** Copy the `[Option<T>; N]` `ArraySource` pattern from
  `messages/tests/common/mod.rs:9-46` instead of a `BTreeMap`-backed `KeyedMap`; ordered by
  construction, so the order unit test goes.
* **N6 (Nit).** `Dead` Ship status in one sentence: `send_to_ship` removes a disconnected Ship and
  returns `NonExistent` (`admirality_api.rs:45-48`).
* **N7 (Nit).** CUJ 2's example costs about 200 s: use `default_params().with_round_deadline_ms(1000)`.
* **N8 (Nits).** `welcome_map` should name `Cell::disc` (`geometry/src/cell.rs:228`); use
  `TargetHasSunk` only for `Bombard` on a sunk target (sunk Ships get no `RoundOpen`); confirm item 23
  is exempt from the `src/conformance` rule.

## Recommended order of edits

1. ZO-M1 (one `StubChart`)
2. ZO-M2
3. N2, N3 (stub fixes)
4. N1 (fixed seeds, plain `Debug`)
5. ZO-M4 (drop the replay)
6. ZO-M3 as narrowed
7. One Open Questions / WG list
8. Wording Majors: critic M1, M10, M13, M14; Stage 6 #5, #6.
