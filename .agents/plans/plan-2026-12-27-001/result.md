# Result: view check in the Admiralty suite

## Changes

All under `src/conformance/src/admiralty/`:

- `conformance/views.rs` (new): `views`, run by `all` and `all_with`. Every `RoundOpen` must carry the view the
  Chart gives that Ship, before and after Ship 0 sinks Ship 1 (Protocol 7.2, 13.6).
- `conformance/helpers/stub_chart.rs`: an afloat Ship now sees every afloat Ship, not only itself. Without this no
  surviving Ship's view changed, so a stale view could not be detected.
- `tests/`: `StaleView` fault, which always sends the starting view; `views` must fail it in round 2.
- `conformance/mod.rs`, `conformance/all.rs`, `admiralty_trait.rs`: export, call and doc line.

## Limits

- In round 1 of a Sequential game, Ships 2 to 5 may be shown the sea before or after the sinking, because the suite
  does not check the order of the Ships. A view that is stale only within that round is therefore not caught.
- Not checked: events, Clues passed to `Chart::learn`, a game with a real Chart, Admiralty and Ship.

## Validation

All pass: `cargo fmt --check`, `cargo check`, `cargo clippy` (pedantic, `-D warnings`),
`cargo test --workspace --all-targets`, `cargo doc` (`-D warnings`, all features), workspace doc tests, and the
9 admiralty tests with and without `--all-features`.

## Questions and answers

1. Q (user): is the admiralty suite written the way the reply suggests (test what is around the Admiralty, with a
   dummy Ship that checks the messages)? A: mostly; views, events and Clues sent by mail were not checked.
2. Q: Want me to add the view check to the admiralty suite? A: "yes, add the view check to the admiralty suite".
