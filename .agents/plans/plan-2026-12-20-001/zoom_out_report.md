# Stage 5: Initial Zoom Out Review

* **Target:** `admiralty_conformance.md` (full file)
* **Context:** `protocol.txt`, `concepts_brief.md`
* **Reviewers:** `egm-zoom-out` (zoom-out standard), `egm-inventive-catalyst` (REVIEW mode). Both ran.
* **Date:** 2026-12-20

## Zoom Out reviewer

**Verdict:** no Blockers, 4 Major, 7 Nits. The design has enough context, targets the real problem,
and reuses existing code. Reuse claims verified against source: `DefaultMap::try_new`
(`geometry/src/map.rs:229`), `check_letters` and `MAX_*` (`messages/.../ship_messages.rs:59`), dropping
the Cartographer endpoint is safe (`admirality_api.rs:230`), the messages crate does no token check,
and no public `KeyedSource` implementation exists.

### Major

* **ZO-M1. The `StubChart<S>` / `Scenario` / per-scenario rule layer is speculative.**
  *Where:* "The stub Chart and its scenarios"; Scenarios table ("Rule changes from the default
  table" is "—" for all six); items 10, 12; Alternatives C, D.
  No scenario overrides a rule, and the Chart never needs the Ship scripts (the harness spawns the
  Ships). *Direction:* one non-generic `StubChart` with the fixed table; a scenario is a harness-side
  value (`name` + `[Script; 6]`); call `A::play::<StubChart>`. Add a generic parameter only when a
  scenario needs different rules.
* **ZO-M2. The stub does not compile with `--all-features`.**
  *Where:* item 10; Verification Plan. `concrete_map` makes `Chart` require `type ChartMap: Map` and
  `fn concrete_map(&self)` (`chart_trait.rs:15-16,56-57`). *Direction:* add both, behind
  `#[cfg(feature = "concrete_map")]`, `ChartMap = DefaultMap`.
* **ZO-M3. Checks enforce readings of open Protocol points.**
  *Where:* item 17 ("no Ship receives a `RoundResult(2)`", the Sequential "message before it"
  clauses); Alternative M; items 14, 15 and the record bullets (Holds recorded as turns). Protocol 7.2
  step 5 says "send every Ship a RoundResult"; 12.4 lists only "accepted submissions"; the brief's §12
  lists both as open. The design defers the conflict order for this reason but enforces these.
  *Direction:* assert only one `GameOver`, last, right reason and outcome; leave the `RoundResult`
  order and the record's Holds unchecked until the WG decides; report both.
* **ZO-M4. The determinism replay costs a lot for little.**
  *Where:* item 19, "The record replays the game". It re-implements an Admiralty loop with its own
  `advance_round` rule, and the stub's `outcome()` ignores Hold turns, so "a record that leaves out a
  turn, or orders turns differently … fails here" is not true. *Direction:* drop it, or narrow the
  claim to "the record contains the declaring or sinking action in the right round".

### Nits

* **ZO-N1.** `chart_use` (item 18) only re-runs scenarios; keep it as the doc-only owner without
  extra runs. Document that an Admiralty wrapping Chart calls in `catch_unwind` hides the panic.
* **ZO-N2.** Broken Admiralties cannot be "thin wrappers over the reference" (item 22) for
  `BatchValidate` and `DoubleGameOver`; say the reference takes a private fault flag, or that each is
  a small copy.
* **ZO-N3.** Reuse `ALL_SHIPS` and the `generate_reported` pattern from
  `chart/conformance/helpers.rs` by making them `pub(crate)`.
* **ZO-N4.** Naming drift: `run::<A, C>` vs `run<A, S: Scenario>`; `TooMuchMail` vs
  `TooManyLetters/Clues/Characters`; `OnTime(plan)` vs `OnTime(fn(Round) -> Action)`.
* **ZO-N5.** The Goals promise a WG report, but the design drops the brief's §12 defect list. Add it
  or point to it.
* **ZO-N6.** Item 23 (`.agents/plans/...`) is outside `src/conformance`; confirm it is exempt.
* **ZO-N7.** "A few seconds" assumes the Admiralty stops collecting once all afloat Ships answered;
  one that waits for the deadline each round (7.2 step 2) takes about 1 s per Simultaneous run, tens
  of seconds for the suite. State the worst case.

## Inventive Catalyst reviewer

The core architecture holds: watchdog thread, scenario by type, "at once or never" Ships, channels
by value. Four false compromises and one nit.

* **IC-1 (Major). The stub can only report by panicking; the spy was dropped.**
  *Where:* "Validate-then-apply check without global state"; item 18; Alternative A. A defensive
  Admiralty (Protocol 11.2) may wrap Chart calls in `catch_unwind` and swallow the panic, and the
  brief's §7 call log (`learn` called, `advance_round` once per round, later the conflict order) is
  lost. *Transform:* a per-run call log owned by the suite: (a) a thread-local
  `Arc<Mutex<Vec<ChartCall>>>` set by the harness on the play thread before `A::play`, read by
  `StubChart::generate`; or (b) a static `Mutex<HashMap<Seed, Sender<ChartCall>>>` keyed by the run's
  seed. `chart_use` asserts on the log. *Costs:* (a) breaks if the Admiralty builds the Chart on its
  own worker thread; (b) is a static that needs cleanup after a leaked run; the replay's fresh stub
  must not write into the run's log.
* **IC-2 (Major). Failures print a seed no public entry point accepts.**
  *Where:* Goals ("so the team can reproduce it"); item 9; public check signatures take only
  `Params`. CUJ 1's reproduction promise is not met. *Transform:* fixed seed when given, random
  otherwise: `all_with_seed::<A>(params, seed)` (and a `seed` argument on each check), or an optional
  environment variable such as `ADMIRALTY_CONFORMANCE_SEED`. *Cost:* one more public item, or
  environment-dependent behaviour.
* **IC-3 (Nit, near Major for run time). Every check replays the same games.**
  *Where:* Checks table; item 7; Alternative I. About 28 games against 12 distinct scenario/mode pairs
  plus 2 reruns. Traceability comes from one assertion module per property, not one run per check.
  *Transform:* each module exposes `assert_<property>(runs: &Runs)`; `all_with` plays each pair once
  and passes the cached runs to every module; the public per-check functions build only what they
  need. *Effect:* about half the games and time.
* **IC-4 (Nit). The watchdog is a fixed total, not progress-based.**
  *Where:* "The harness" step 4; Fixed values. Defaults: about 9.2 s to detect a hang; a 1000 ms
  deadline makes it about 38 s. *Transform:* Ships bump a shared heartbeat on every received message;
  fail after `k × round_deadline_ms + margin` with no progress (`k ≥ 2`), keeping the total as an
  outer limit.
* **IC-5 (Nit). The design both hides and prints the seed.**
  *Where:* "The game record" (`seed: <hidden>`) against the `[conformance] … seed=…` line and `fail`.
  Protocol 12.2 governs components' logs in real games; the stub's seed reveals nothing. *Transform:*
  scope the rule in the record's doc, derive `Debug` normally, or keep the hiding and state that the
  harness prints the seed on purpose.
* **Also noted:** after a timeout the leaked Admiralty still holds the channel endpoints, so the
  harness must skip joining the Ship threads (step 5), or it blocks too.

## Overlaps

* ZO-N1 and IC-1 both find that `catch_unwind` in an Admiralty defeats the `chart_use` panic.
* ZO-M4 and IC-1 both touch the replay: ZO-M4 finds it weak, IC-1 notes the replay's stub must not
  share the run's log.
* ZO-N7 and IC-3/IC-4 all concern suite run time.
