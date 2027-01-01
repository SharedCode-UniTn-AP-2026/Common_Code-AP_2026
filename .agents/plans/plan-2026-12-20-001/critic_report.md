# Stage 7: Critic Review (round 1)

* **Target:** `admiralty_conformance.md`, FeatureRange lines 1–417
* **Context:** `protocol.txt`, `concepts_brief.md`
* **Reviewers:** `egm-design` (feature-spec standard), `egm-structural` (feature-spec standard),
  `egm-style`. All three ran.
* **Date:** 2026-12-20
* **Totals:** 2 Blockers, 25 Majors, about 22 Nits before deduplication. After merging overlaps:
  1 Blocker, 14 Majors, Nits listed last.

Finding ids are `<reviewer>-1-<n>` (D = design, S = structural, ST = style). Merged findings list
every source id.

## 🔴 Blocker

* **B1. No Risks & Mitigations section.** (D-1-1, S-1-1)
  *Where:* whole spec; risk material is scattered ("A hung Admiralty thread is leaked", line 260;
  "Reliability", line 411; "to be revisited with the WG", line 322). The feature-spec standard
  requires failure modes, security implications, limits and mitigations.
  *Fix:* add `## Risks & Mitigations`, one entry per risk: leaked hung thread, full channels
  (Protocol 13.4), provisional record and map, watchdog budget on slow CI, `OnTime` timing on a loaded
  machine, stub drift from the `Chart` trait, seed printed on stderr, defensive `catch_unwind`
  silencing the stub (M2), and Ship joins hanging (M3).

## 🟡 Major

* **M1. "Rejected by author" without a link; weak rejection reasons.** (D-1-2 [Blocker in source],
  S-1-2, S-1-3, ST-1-7)
  *Where:* Alternatives A–F and M (lines 312, 321, 330, 337, 345, 352, 402); "The reviewers' worry"
  (line 313). The Alternatives Rule forbids unlinked attributions. Alternative A's con ("the Admiralty
  no longer chooses the `Params`") also holds for the chosen design, where the suite picks the
  `Params`; its real cost (the stub cannot be inspected after the run, which forces the panic spy) is
  not stated.
  *Fix:* drop the attributions or link the decision record (the brief's Key Decisions); give each
  alternative its concrete trade-off.
* **M2. The validate-then-apply panic can be silenced, and can fail a correct Admiralty.** (D-1-3;
  also Stage 5 IC-1, ZO-N1)
  *Where:* "Validate-then-apply check without global state" (lines 217–222); `chart_use` (276).
  Silenced: an Admiralty following Protocol 11.2 may wrap Chart calls in `catch_unwind`. False
  failure: Protocol 8.2 says `validate` "may be called speculatively", so validate(B) between
  validate(A) and apply(A) trips the counter; 7.2 and 8.2 conflict and the spec silently picks 7.2.
  *Fix:* make a violation observable without the panic (e.g. a poisoned flag that changes `outcome()`);
  state the 7.2-vs-8.2 reading and report it to the WG; possibly count only `Ok` validates.
* **M3. Joining the Ship threads can freeze `cargo test`.** (D-1-4; also Stage 5 IC note)
  *Where:* lines 158–160, harness step 5 (257), CUJ 3. Ship threads end only when the Admiralty's
  endpoints drop, which does not happen if the Admiralty moved them into its own thread or leaked them,
  or after a timeout.
  *Fix:* Ships send their transcripts over a channel and the harness uses `recv_timeout`; report "the
  Admiralty kept its endpoints alive after returning" as a named failure.
* **M4. Timing claims are not backed.** (D-1-5, ST-1-5, ST-1-6, S-1-17; also Stage 5 ZO-N7, IC-4)
  *Where:* lines 38–40, 240–241, 253–256, 288–292, 409–412. (a) An Admiralty that waits the full
  deadline every round (Protocol 7.2 step 2) is conforming and makes the suite take tens of seconds;
  `Dead` Ships also cost deadlines; the watchdog `factor` and "several times" have no value.
  (b) "No assertion depends on how fast a thread runs" is false: an `OnTime` Ship must answer within
  the deadline, and `cargo test` runs tests in parallel.
  *Fix:* give the factor (≥ 6 plus slack) and an honest worst-case run time; state the scheduling
  assumption as a risk; consider having the harness report "environment too slow" when an `OnTime`
  Ship misses a deadline.
* **M5. Protocol interpretations are decided silently; no WG report section; Open Questions
  incomplete.** (D-1-6, S-1-7, S-1-8; also Stage 5 ZO-M3, ZO-N5)
  *Where:* Goals line 58 promises the report; Open Questions (73–76) lists only the record type.
  Readings built into checks without being listed: Alternative M (no `RoundResult` in the ending
  round); `Hold` recorded for timed-out and rejected turns (Protocol 12.4 says "accepted
  submissions"); letters dropped with a refused action; 13.4 vs 7.1; the missing "Rejected" message
  (7.2); `Rejection` sub-enums missing in `views`; chars vs bytes (9.1); 7.2 vs 8.2 (M2); minimum
  `Params`; the `Welcome` map; the conflict order.
  *Fix:* add `## Protocol Points Reported to the WG` (section, chosen reading, dependent check) and
  complete Open Questions with owner and interim behaviour.
* **M6. The `RoundResult` rule contradicts Alternative M, and the decision lives only in an
  alternative.** (S-1-5; also Stage 6 #10)
  *Where:* Goals line 43, `rounds` row (272) vs Alternative M (397–403). The round-cap round is also
  unspecified.
  *Fix:* move the decision into the Technical Plan ("Message order at game end"), qualify the Goal and
  the `rounds` row, state the round-cap case.
* **M7. "As the decision says" cites nothing and widens the decision.** (S-1-9, ST-1-3; also Stage 6
  #15)
  *Where:* lines 194–195. The brief's decision covers only timed-out `Hold`s; the spec adds rejected
  submissions.
  *Fix:* cite Protocol 7.2 / 11.1 for the reading, and list it as a WG point.
* **M8. Seed and mode: hidden in `Debug`, printed by the harness; mode not hidden at all.** (D-1-10,
  S-1-4, ST-1-1; also Stage 5 IC-2, IC-5, Stage 6 #1)
  *Where:* lines 196–197 vs 54–55, 259–260. Protocol 12.2 says "the generation seed **and turn mode**
  must never be logged".
  *Fix:* state that 12.2 governs components' game logs, not suite diagnostics, and derive `Debug`
  normally; or hide both and stop printing them. Pair with a seeded entry point so a printed seed can
  be fed back.
* **M9. `Post` and `Treasure` and the replay are undefined in the spec.** (S-1-6, D-1-9; also Stage 5
  ZO-M4)
  *Where:* `determinism` row (277), Goals 51–52. The scenarios appear only in the Detailed
  Implementation; the replay's steps (`advance_round` timing, `learn`, turns after a correct Declare)
  are unstated, and the replay proves little with this stub.
  *Fix:* define the scenarios in the Technical Plan; define the replay or drop it.
* **M10. Failure-message contents differ between sections.** (S-1-10)
  *Where:* Goal line 54 vs CUJ 1 (85–87); neither matches the brief's §10 (last messages per Ship).
  *Fix:* one canonical list under "The harness", referenced by the Goal and CUJ 1.
* **M11. `welcome` skips `weather_seed`.** (D-1-7)
  *Where:* `welcome` row (271). Protocol 5.2: the weather seed must not be the generation seed;
  leaking it lets a Ship regenerate the world.
  *Fix:* stub `weather_seed()` differs from `seed`; assert `Welcome.weather_seed == chart.weather_seed()`
  and `!= seed`.
* **M12. `GameOver.outcome` is unchecked; no all-sunk scenario.** (D-1-8)
  *Where:* `game_over` row (275). Protocol 7.1: a Ship still playing gets `Some(outcome)`, one that
  sank gets `None`; all-sunk is singled out.
  *Fix:* assert `outcome` per reason; add an all-sunk scenario.
* **M13. "Option A" collides with Alternative A.** (ST-1-2; also Stage 6 #5)
  *Where:* line 154. *Fix:* drop the label.
* **M14. Over-absolute claim about where faults lie.** (ST-1-4)
  *Where:* lines 31–32, "the fault is in the Admiralty". A failure can come from the `messages`
  crate or the suite's own stub. *Fix:* "a failing check points at the Admiralty rather than at
  another group's Ship or Chart."

## 🟢 Nits

* Goal line 49 "every Ship receives exactly one `GameOver`": qualify for `Dead` Ships and full
  channels. (S-1-11)
* Alternative formatting is inconsistent (G–L have no prefix and state the adopted design). (S-1-12,
  ST-1-13)
* "fixed in the Detailed Implementation" should match the heading "Detailed Implementation Plan".
  (S-1-13)
* Non-Goals omit `SetMode` from the Cartographer commands. (S-1-14)
* Name `all_with::<A>(params)` in the Goal and CUJ 2. (S-1-15)
* Cite 11.1/11.2 rather than "11"; line 27 cites no section. (S-1-16, ST-1-8)
* "one Ship sent nonsense" → "malformed or hostile input". (ST-1-9)
* `factor`, `margin`, "several times" have no values (merged into M4). (ST-1-10)
* "acceptable in a test process" needs a reason. (ST-1-11)
* "a few deliberately broken Admiralties" → "five". (ST-1-12)
* "tester" vs "team": use one. (ST-1-14)
* Checks table cites "(5.2)": use "Protocol 5.2". (ST-1-15)
* "components must not depend on `tracing`": cite CLAUDE.md / the logging crate doc, or drop.
  (ST-1-16)
* `mail` checks `from`/`round` only; assert text and Clues unchanged. (D-1 nit)
* CUJ 2's example keeps round cap 200, so a Silent scenario takes about 200 s. (D-1 nit)
* `StaleToken` in round 1 is unspecified in the spec. (D-1 nit)
* How the harness reports `play` returning `Err(GenError)` is unstated. (D-1 nit)
* `thread::spawn` needs `A: 'static` and `C: 'static`; state the bounds. (D-1 nit)
* `all_with` validates only round cap and deadline. (D-1 nit)
* A Ship thread that dies mid-game (Protocol 5.1) is not covered, only "dead before Welcome". (D-1 nit)

## Failed reviewers

None.
