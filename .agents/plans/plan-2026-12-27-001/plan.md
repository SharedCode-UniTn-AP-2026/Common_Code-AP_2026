# Plan: view check in the Admiralty suite

Goal: an Admiralty that updates the Chart but sends Ships an outdated or wrong `ShipView` must fail.

1. `helpers/stub_chart.rs`: an afloat Ship sees every afloat Ship. Until now it saw only itself, so no
   surviving Ship's view ever changed and a stale view could not be detected.
2. `conformance/views.rs`: play `BROADSIDE` in both modes and compare each `RoundOpen` view with the view
   a `StubChart` gives before and after the bombardment (Protocol 7.2, 13.6). In round 1 of a Sequential game
   a Ship may open on either side of the bombardment, so both views are accepted, except for Ships 0 and 1.
3. Export it from `conformance/mod.rs`, call it in `all_with`, and list it in the `Admiralty` trait doc.
4. `tests/`: a `StaleView` fault in the reference Admiralty, which the new check must catch.

Out of scope: events, Clues passed to `Chart::learn`, a game with a real Chart.
