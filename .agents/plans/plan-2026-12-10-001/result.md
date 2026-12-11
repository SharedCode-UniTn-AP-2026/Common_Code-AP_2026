# Result: Expand `Chart` Conformance Suite

## Changes

- [src/conformance/Cargo.toml](../../../src/conformance/Cargo.toml)
  - Added `islandtrait = { workspace = true }` (needed for `IslandResponse` inside `Event::Answered`).
  - Kept `messages` pointing to `branch = "messages-merge-main"` (`# UPDATE ONCE MERGED`) after verifying `messages = { workspace = true }` does not yet expose `Action`.
- [src/conformance/src/chart/helpers.rs](../../../src/conformance/src/chart/helpers.rs)
  - Added generic conformance test helpers: `ALL_SHIPS`, `generate_with`, `ship_views_eq`, `spectator_views_eq`, `assert_charts_match`, `ChartSnapshot` (`capture`, `assert_unchanged`), `assert_map_invariants` (corner clear-water rules, direction order, deterministic iterators, clear-water BFS connectivity, island/cliff separation and counts), `assert_views_consistent` (anti-leak check against `geometry::visible` and ally vision), `assert_reports_no_leak`, and `universal_true_clue`.
- [src/conformance/src/chart/methods.rs](../../../src/conformance/src/chart/methods.rs)
  - Added conformance functions covering `Chart` methods beyond `generate()`:
    - `all`: runs `generate` plus all new method suites.
    - `generate_invariants`: checks `params`, `round == 1`, `outcome == None`, `is_sunken == false`, `weather_seed` stream independence, and `assert_map_invariants` across multiple `Params` configurations (including zero cliffs/rocks).
    - `determinism`: checks identical generation and identical multi-round replay across two `Chart` instances.
    - `views`: checks `view_for` purity, out-of-roster `ShipId` handling, round-1 mutual invisibility, and consistency with `spectator_view`.
    - `validate_and_unit_actions`: checks `validate` non-mutation on `Err` and unapplied `Ok`, unknown `ShipId` rejection, `NotMoored`, `NotAllied`, `Hold`, and wrong `Declare` broadcasting `Event::Declared` to all 6 ships without ending the game.
    - `advance_round_and_round_cap`: checks round increment, `Outcome::RoundCap` trigger at `round_cap`, and tie-breaking ranking order.
    - `learn_and_ranking`: checks `learn` clue storage, monotonicity, invalid `ShipId` safety, zero leaks into other ships' views, and that unissued clues do not count as `full_clues` in `Outcome::RoundCap`.
- [src/conformance/src/chart/mod.rs](../../../src/conformance/src/chart/mod.rs)
  - Registered `helpers` and `methods` and re-exported `methods::*`.

## Deferred Scope (Blocked by Upstream Crate Split)

Tests that construct `Action::Move { to }`, `Action::Moor { island }`, `Action::Bombard { target }`, `Action::ProposeAlliance { to }`, or `Action::AcceptAlliance { proposer }` (movement, rocks, island mooring/clues/repairs, bombardment/sinking/inheritance, alliances, `AllSunk`, and winning `Declare`) are deferred until `messages` (`branch = "messages-merge-main"`) is merged into the workspace: right now `messages` pulls a second copy of `ap-2026-common-code-geometry` (`Cell`) and `ap-2026-common-code-shared` (`IslandId`, `ShipId`) from git, causing `E0308` type mismatches against the workspace `geometry` and `shared` crates used by `Chart`.

## Validation

- `cargo fmt -p ap-2026-common-code-conformance -- --check`: passed.
- `cargo clippy -p ap-2026-common-code-conformance --all-targets -- -D warnings -W clippy::pedantic`: passed with 0 warnings.
- `cargo test -p ap-2026-common-code-conformance`: compiled and ran (0 crate-local unit tests; generic functions are exported for `Chart` implementors to invoke).
- `cargo doc -p ap-2026-common-code-conformance --no-deps`: passed with 0 warnings in the newly added files (`helpers.rs`, `methods.rs`, `mod.rs`); 5 pre-existing broken intra-doc link warnings remain in untouched `chart_trait.rs`, `conformance.rs`, and `outcome.rs`.

## Questions and Answers

- **Q:** How can you verify the correct functionality of the other functions of `Chart` (besides `generate()`)?
  **A:** Using dynamic scenario driving and invariant assertions against `map()`, `spectator_view()`, `view_for()`, `validate()`, `apply()`, `advance_round()`, and `learn()` (documented in full in the initial response).
- **Q:** Should I implement the conformance tests in `src/conformance`?
  **A:** User replied "yes".
- **Q:** Build/API definitions blocker raised when `messages-channel-lib` failed to compile and `ShipView`/`SpectatorView`/`Rejection` shapes were missing.
  **A:** User provided the updated final Protocol PDF and updated `Cargo.toml` / `chart_trait.rs`.
