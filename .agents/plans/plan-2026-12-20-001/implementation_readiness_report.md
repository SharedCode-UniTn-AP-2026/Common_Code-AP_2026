# Stage 9: Implementation Readiness Test (round 1)

* **Target:** `admiralty_conformance.md`, DetailedRange lines 418–709
* **Context:** `protocol.txt`, `concepts_brief.md`
* **Reviewers:** `egm-implementation-readiness` (implementation-readiness standard),
  `egm-codebase-details` (implementation-readiness standard), `egm-style`. All three ran.
* **Date:** 2026-12-20
* **Verdict:** not ready. After merging: 4 Blockers (all compile errors), 9 Majors, Nits last.

Ids: IR = implementation readiness, CD = codebase details, ST = style. Merged findings list all ids.

## 🔴 Blockers (the plan does not compile as written)

* **B1. `TurnToken::new(token + 1)` cannot be written.** (IR-1-1, CD-1-B2)
  *Where:* item 11, line 576. `TurnToken { nonce: u64 }` has a private field, no getter, a hidden
  `Debug`; only `new(u64)`, `Clone`, `PartialEq`/`Eq` are public (`shared/src/turntoken.rs:8-25`).
  *Fix:* `ForgedToken` uses `TurnToken::new(0)`, or `TurnToken::new(1)` if that equals the received
  token. `StaleToken` (clone the previous token) is fine.
* **B2. `A: 'static` is missing.** (IR-1-2, CD-1-B3)
  *Where:* items 4, 7, 9. `thread::spawn` needs `F: 'static`, so a closure generic over `A` needs
  `A: 'static` (E0310). *Fix:* `pub trait Admiralty: 'static`.
* **B3. The stub lacks `ChartMap` / `concrete_map()`; `--all-features` fails.** (CD-1-B1; also Stage 5
  ZO-M2, Stage 8)
  *Where:* item 10; Verification line 699; `chart_trait.rs:15-16,56-57`. *Fix:*
  `#[cfg(feature = "concrete_map")] type ChartMap = DefaultMap;` and `concrete_map()` returning a
  clone of the map.
* **B4. `validate(&self)` cannot increment a plain counter.** (CD-1-B4, IR-1-5)
  *Where:* item 10, lines 553–556; `chart_trait.rs:30`. *Fix:* `std::cell::Cell<u64>` (imported under
  another name, since `geometry::Cell` is in use); the private `ValidatedAction` derives `Debug`. (If
  Stage 8 N2 is applied, the counter counts applies, which happen in `&mut self`, and this blocker
  disappears.)

## 🟡 Majors

* **M1. Broken Admiralties have no mechanism, and their tests cannot show which check fails.**
  (IR-1-4, CD-1-M2; also Stage 6 #7, Stage 5 ZO-N2)
  *Where:* items 20, 22. "Thin wrappers over the reference" needs hooks item 21 does not define; how
  `PanicsOnForgedToken` tells forged from stale, and where `NeverReturns` hangs, are unstated; tests
  only assert `catch_unwind(...).is_err()`.
  *Fix:* a crate-private `Faults { no_welcome, double_game_over, batch_validate, panic_on_bad_token,
  never_return }` read by `play_with(faults, …)`; give each hang/panic point exactly (e.g.
  `NeverReturns` parks after sending every `GameOver`); each test calls its targeted check (Stage 8
  recommends against matching panic text).
* **M2. `OnTime(fn(Round) -> Action)` cannot express "Move to its own corner".** (IR-1-3, CD-1-N1)
  *Where:* Hostile row (444), item 11. *Fix:* `Move { to: Cell { q: 0, r: 0 } }`; every `Move` is
  refused anyway.
* **M3. Clippy pedantic attributes are missing.** (CD-1-M1)
  *Where:* items 4, 5, 7, 11. `#[must_use]` on `welcome_map`, `default_params`, `GameRecord::new`,
  `Turn::new`; `# Errors` on `play`; `sail(script, channels)` by value trips `needless_pass_by_value`
  (take `&ShipChannelManager`, the thread closure owns it).
* **M4. The `Dead` Ship races with `Welcome`.** (CD-1-M3, IR-1-9)
  *Where:* lines 238, 579. *Fix:* the harness drops that Ship's manager before spawning the Admiralty;
  no thread, empty transcript.
* **M5. The `all` doc example would run under `cargo test --doc`.** (CD-1-M4, IR-1-16)
  *Where:* item 7, line 522. *Fix:* mark it `ignore`, as `chart/conformance/all.rs:12-17` does.
* **M6. The replay's claim and steps.** (ST-1-1, ST-1-7, IR-1-13; also Stage 5 ZO-M4, Stage 8 A1)
  *Where:* item 19, lines 651–657. "A record that leaves out a turn … fails here" is false (Holds do
  not change the stub's `Outcome`); "whenever … and after the last one, unless" is ambiguous; `learn`
  order differs from the reference. *Fix:* drop the replay (Stage 8) or narrow the claim and fix the
  steps.
* **M7. Timing claims.** (ST-1-3, ST-1-4)
  *Where:* lines 430, 508–509, 706–707. 50 ms is unmeasured; "no assertion depends on timing" is false;
  "under 30 s on a laptop" is not derived and disagrees with line 410. *Fix:* state the scheduling
  assumption; derive the budget (about 4 s of `Silent` deadlines + 3.2 s for `NeverReturns`).
* **M8. The `RUSTDOCFLAGS` command is wrong.** (ST-1-2)
  *Where:* line 704. Unquoted, POSIX shells run a program named `warnings`; PowerShell rejects the
  form. *Fix:* `RUSTDOCFLAGS="-D warnings" cargo doc …` (bash) and the PowerShell form.
* **M9. Item 1 reverses a brief decision without saying so; path root is wrong for item 23.**
  (ST-1-5, ST-1-6, IR-1-18, CD-1-N8)
  *Where:* lines 459–460, 682; line 420 vs item 23. *Fix:* "reverses the Concepts Brief decision";
  "items 1–22 are relative to `src/conformance/`, item 23 to the repository root"; rephrase
  `result.md`'s "questions and answers of this conversation".

## 🟢 Nits

* `view_for` contents unspecified: `Afloat { position: corner, hull: params.hull_strength, moored:
  false, ally: None, owned_clues: empty }`; sunk → `Some(Sunk{..})` or `None`; `ship_position` scope;
  `ShipView` is not `Clone`, rebuild per call; `events` empty. (IR-1-7, CD-1-N3)
* `weather_seed` returns the generation seed (Protocol 5.2); derive it, e.g. `seed.rotate_left(32)`.
  (IR-1-7; also Stage 8 N3)
* `GameOver.round` is the round just played, not `chart.round()` (which is `round_cap + 1` after the
  last advance). (IR-1-6)
* Script details: which action the hostile and mail scripts submit (`Hold`); the over-limit letters'
  `to` and `Clue` values (e.g. `Clue::Within { centre: origin, radius: 0 }` × `MAX_CLUES + 1`);
  `Mailer`'s clues (empty); format of `<ship>`. (IR-1-8, CD-1-N2)
* Harness behaviour when `play` returns `Err(GenError)`: panic uniformly. (IR-1-10)
* Every public check enforces the minimum `Params`, not only `all_with`. (IR-1-11)
* Maximum `archipelago_radius`; watchdog in `u64` with `saturating_mul`, then `Duration`. (IR-1-12,
  CD-1-N6)
* Visibility: `pub(crate) mod helpers`; `tests/mod.rs` declares `mod reference; mod broken;`; define
  the minimum `Params` used by tests. (IR-1-14, CD-1-N7)
* `Run` should store `scripts: [Script; 6]` for `fail`; replace "e.g." with the definitive helper list.
  (IR-1-15, ST-1-10)
* Who draws the seed (`run` takes it; each check draws it, or use fixed seeds per Stage 8 N1). (IR-1-17)
* `KeyedMap` bounds `K: EntityId + Ord + Debug + Send, V: Debug + Send`; or copy the `ArraySource`
  pattern (Stage 8 N5). (CD-1-N4)
* Use `ShipId::ALL` and the `rand::rng().random()` + `RngExt` pattern. (CD-1-N5)
* Possible `dead_code` on unread `Run` fields. (CD-1-N9)
* Naming drift: `run::<A, C>` vs `run<A, S>`; `TooMuchMail` vs the three scripts. (CD-1-N8)
* Wording: give the Protocol 7.2 panic text; "cite the spec" → "cite the Protocol section";
  `game_over` should say "in both modes"; "live Ships" → "Ships other than the `Dead` one";
  "respectively" for the mail scripts; "Protocol 7.3 against 11.1" → say why; "Delivery is not
  required (Protocol 9.1)"; channel-capacity wording; "smallest" → "minimal"; "marked as such" → a
  `provisional: Protocol 13.2` comment; name `NeverReturns`; spell out the `--all-features` command;
  `missing_docs` only requires docs to exist. (ST-1-8 to ST-1-19)

## Failed reviewers

None.
