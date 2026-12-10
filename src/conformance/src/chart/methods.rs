//! Conformance tests for [`Chart`] methods beyond [`Chart::generate`].
//!
//! Note: tests that construct [`Action::Move`], [`Action::Moor`], [`Action::Bombard`],
//! [`Action::ProposeAlliance`], or [`Action::AcceptAlliance`] are currently deferred
//! until the `messages` dependency in `Cargo.toml` is merged into the workspace
//! (right now `messages` pulls a separate version of `geometry::Cell` and
//! `shared::{IslandId, ShipId}`).

use super::helpers::{
    ALL_SHIPS, ChartSnapshot, assert_charts_match, assert_map_invariants, assert_reports_no_leak,
    assert_views_consistent, generate_with, universal_true_clue,
};
use super::{Chart, Outcome, generate};
use geometry::Map;
use messages::messages::info_types::Action;
use shared::{Params, ShipId};
use std::collections::BTreeSet;
use views::{Event, Rejection, ShipStatus};

/// Runs the full available conformance suite for a [`Chart`] implementation.
///
/// # Panics
///
/// Panics if any [`Chart`] conformance test fails.
pub fn all<C: Chart>() {
    generate::<C>();
    generate_invariants::<C>();
    determinism::<C>();
    views::<C>();
    validate_and_unit_actions::<C>();
    advance_round_and_round_cap::<C>();
    learn_and_ranking::<C>();
}

/// Verifies [`Chart::params`], [`Chart::map`], [`Chart::weather_seed`], [`Chart::round`],
/// [`Chart::outcome`], and [`Chart::is_sunken`] invariants on freshly generated charts.
///
/// # Panics
///
/// Panics if initial state, map geometry/connectivity/counts, or `weather_seed` stream
/// independence violates the specification.
pub fn generate_invariants<C: Chart>() {
    let configs = [
        Params::default(),
        Params::default().with_cliff_count(0).with_rock_count(0),
        Params::default()
            .with_archipelago_radius(6)
            .with_vision_range(3)
            .with_island_count(2)
            .with_cliff_count(0)
            .with_rock_count(2),
    ];

    for params in configs {
        let (seed, chart) = generate_with::<C>(&params, 10_000);

        let returned = chart.params();
        assert_eq!(returned.archipelago_radius, params.archipelago_radius);
        assert_eq!(returned.island_count, params.island_count);
        assert_eq!(returned.cliff_count, params.cliff_count);
        assert_eq!(returned.rock_count, params.rock_count);
        assert_eq!(returned.vision_range, params.vision_range);
        assert_eq!(returned.bombard_range, params.bombard_range);
        assert_eq!(returned.bombard_damage, params.bombard_damage);
        assert_eq!(returned.hull_strength, params.hull_strength);
        assert_eq!(returned.round_cap, params.round_cap);

        assert_eq!(chart.round(), 1, "initial round must be 1");
        assert_eq!(chart.outcome(), None, "initial outcome must be None");
        for id in ALL_SHIPS {
            assert!(!chart.is_sunken(id), "ship {id:?} must start afloat");
        }

        let ws = chart.weather_seed();
        assert_ne!(ws, seed, "weather_seed must differ from generation seed");
        if let Ok(other) = C::generate(ws, &params) {
            let same_water =
                chart.map().water_cells().collect::<Vec<_>>() == other.map().water_cells().collect::<Vec<_>>();
            let same_ws = chart.weather_seed() == other.weather_seed();
            assert!(
                !(same_water && same_ws),
                "weather_seed must not replay the generation RNG stream"
            );
        }

        assert_map_invariants(chart.map(), &params);
    }
}

/// Verifies deterministic generation and deterministic replay across identical action sequences.
///
/// # Panics
///
/// Panics if generating twice with the same `(seed, params)` or replaying the same
/// sequence of actions produces divergent state or reports.
pub fn determinism<C: Chart>() {
    let params = Params::default().with_round_cap(6);
    let (seed, mut chart_a) = generate_with::<C>(&params, 10_000);
    let mut chart_b = C::generate(seed, &params).expect("same seed must succeed deterministically");

    assert_charts_match(&chart_a, &chart_b);

    for round in 1..=3 {
        assert_eq!(chart_a.round(), round);
        for (idx, &id) in ALL_SHIPS.iter().enumerate() {
            let action = if idx == usize::try_from(round).unwrap_or(0) {
                Action::Declare
            } else {
                Action::Hold
            };
            let va = chart_a.validate(id, &action).expect("valid action");
            let vb = chart_b.validate(id, &action).expect("valid action");
            chart_a.apply(va);
            chart_b.apply(vb);
        }
        let ra = chart_a.advance_round();
        let rb = chart_b.advance_round();
        assert_eq!(ra.len(), rb.len(), "report count mismatch in round {round}");
        for (pa, pb) in ra.iter().zip(rb.iter()) {
            assert_eq!(pa.to, pb.to, "report recipients mismatch in round {round}");
            assert_eq!(pa.event, pb.event, "report event mismatch in round {round}");
        }
        assert_charts_match(&chart_a, &chart_b);
    }
}

/// Verifies [`Chart::view_for`] and [`Chart::spectator_view`] purity, filtering, and bounds.
///
/// # Panics
///
/// Panics if views leak out-of-sight ships, disagree with `spectator_view`, mutate state,
/// or fail on out-of-roster [`ShipId`] values.
pub fn views<C: Chart>() {
    let params = Params::default();
    let (_seed, chart) = generate_with::<C>(&params, 10_000);

    let snap = ChartSnapshot::capture(&chart);
    assert!(chart.view_for(ShipId(6)).is_none());
    assert!(chart.view_for(ShipId(255)).is_none());
    let _ = chart.is_sunken(ShipId(6));
    let _ = chart.is_sunken(ShipId(255));
    snap.assert_unchanged(&chart);

    assert_views_consistent(&chart);

    let corners = chart.map().corners();
    for (idx, &viewer) in ALL_SHIPS.iter().enumerate() {
        let view = chart.view_for(viewer).expect("afloat ship must have view");
        match &view.ship_status {
            ShipStatus::Afloat {
                position,
                hull,
                moored,
                ally,
                owned_clues,
            } => {
                assert_eq!(*position, corners[idx], "ship {viewer:?} must start on corner {idx}");
                assert_eq!(*hull, params.hull_strength);
                assert!(!moored);
                assert_eq!(*ally, None);
                assert!(owned_clues.is_empty());
            }
            ShipStatus::Sunk { .. } => panic!("ship {viewer:?} must start afloat"),
        }

        // Round 1: archipelago_radius > vision_range, so no rival may be visible.
        for &other in &ALL_SHIPS {
            if other == viewer {
                assert_eq!(*view.ship_position.get(other), Some(corners[idx]));
            } else {
                assert_eq!(
                    *view.ship_position.get(other),
                    None,
                    "round 1 view for {viewer:?} leaked {other:?}"
                );
            }
        }
    }
}

/// Verifies [`Chart::validate`] purity/rejections and [`Chart::apply`] for unit [`Action`]s.
///
/// # Panics
///
/// Panics if `validate` mutates state, accepts illegal actions, panics on unknown ships,
/// or if `Hold` / wrong `Declare` behave incorrectly.
pub fn validate_and_unit_actions<C: Chart>() {
    let params = Params::default().with_round_cap(10);
    let (_seed, mut chart) = generate_with::<C>(&params, 10_000);

    // Invalid ship id must be rejected without panicking or mutating state.
    let snap = ChartSnapshot::capture(&chart);
    assert!(chart.validate(ShipId(99), &Action::Hold).is_err());
    snap.assert_unchanged(&chart);

    // Rejections for preconditions not met on round 1.
    for id in ALL_SHIPS {
        let snap_ship = ChartSnapshot::capture(&chart);
        assert_eq!(
            chart
                .validate(id, &Action::AskClue)
                .expect_err("not moored must reject"),
            Rejection::NotMoored
        );
        assert_eq!(
            chart
                .validate(id, &Action::BreakAlliance)
                .expect_err("not allied must reject"),
            Rejection::NotAllied
        );
        // Unapplied Ok validation must also leave state untouched.
        assert!(chart.validate(id, &Action::Hold).is_ok());
        assert!(chart.validate(id, &Action::Declare).is_ok());
        snap_ship.assert_unchanged(&chart);
    }

    // Apply Hold for ships 1..6 and wrong Declare on corner 0 for ship 0.
    let corner_0 = chart.map().corners()[0];
    let declare_action = chart.validate(ShipId(0), &Action::Declare).expect("Declare is valid");
    chart.apply(declare_action);
    assert_eq!(chart.outcome(), None, "declaring on a corner must not win the game");

    for &id in &ALL_SHIPS[1..] {
        let hold = chart.validate(id, &Action::Hold).expect("Hold is valid");
        chart.apply(hold);
    }

    let reports = chart.advance_round();
    assert_reports_no_leak(&chart, &reports);
    assert_views_consistent(&chart);
    assert_eq!(chart.outcome(), None);

    let declared_broadcast = reports.iter().any(|r| {
        matches!(
            r.event,
            Event::Declared { ship, cell } if ship == ShipId(0) && cell == corner_0
        ) && ALL_SHIPS.iter().all(|id| r.to.contains(id))
    });
    assert!(
        declared_broadcast,
        "wrong Declare must broadcast Event::Declared to all 6 ships"
    );
}

/// Verifies [`Chart::advance_round`] progression and [`Outcome::RoundCap`] ranking.
///
/// # Panics
///
/// Panics if `round` fails to increment each round, `outcome` triggers early or late,
/// or the final `RoundCap` ranking is invalid.
pub fn advance_round_and_round_cap<C: Chart>() {
    let cap = 5;
    let params = Params::default().with_round_cap(cap);
    let (_seed, mut chart) = generate_with::<C>(&params, 10_000);

    for expected_round in 1..=cap {
        assert_eq!(chart.round(), expected_round);
        assert_eq!(chart.outcome(), None);

        for id in ALL_SHIPS {
            let hold = chart.validate(id, &Action::Hold).expect("Hold is valid");
            chart.apply(hold);
        }
        let reports = chart.advance_round();
        assert_reports_no_leak(&chart, &reports);
        assert_views_consistent(&chart);
    }

    let outcome = chart.outcome().expect("outcome must be Some after round_cap");
    match outcome {
        Outcome::RoundCap { ranking } => {
            assert_eq!(ranking.len(), 6);
            for (idx, standing) in ranking.iter().enumerate() {
                assert_eq!(
                    standing.ship, ALL_SHIPS[idx],
                    "tied 0-clue ranking must break ties by ascending ShipId"
                );
                assert_eq!(standing.full_clues, 0);
                assert_eq!(standing.sunk_round, None);
            }
        }
        other => panic!("expected Outcome::RoundCap, got {other:?}"),
    }
}

/// Verifies [`Chart::learn`] clue storage, monotonicity, and ranking integrity.
///
/// # Panics
///
/// Panics if `learn` fails to record clues, shrinks existing clues, panics on an unknown
/// [`ShipId`], or awards `full_clues` ranking credit for unissued clues.
pub fn learn_and_ranking<C: Chart>() {
    let cap = 3;
    let params = Params::default().with_round_cap(cap);
    let (_seed, mut chart) = generate_with::<C>(&params, 10_000);

    let target = ShipId(2);
    let clue_a = universal_true_clue(params.archipelago_radius);
    let clue_b = universal_true_clue(params.archipelago_radius.saturating_add(5));

    // Must not panic on invalid ShipId.
    chart.learn(ShipId(99), &[clue_a]);

    chart.learn(target, &[clue_a]);
    let clues_after_first = match chart.view_for(target).expect("ship afloat").ship_status {
        ShipStatus::Afloat { owned_clues, .. } => owned_clues,
        ShipStatus::Sunk { .. } => panic!("ship must be afloat"),
    };
    assert!(clues_after_first.contains(&clue_a));

    chart.learn(target, &[clue_b]);
    let clues_after_second = match chart.view_for(target).expect("ship afloat").ship_status {
        ShipStatus::Afloat { owned_clues, .. } => owned_clues,
        ShipStatus::Sunk { .. } => panic!("ship must be afloat"),
    };
    assert!(clues_after_first.is_subset(&clues_after_second));
    assert!(clues_after_second.contains(&clue_b));

    assert_views_consistent(&chart);

    for _ in 1..=cap {
        for id in ALL_SHIPS {
            let hold = chart.validate(id, &Action::Hold).expect("Hold is valid");
            chart.apply(hold);
        }
        let _ = chart.advance_round();
    }

    match chart.outcome().expect("round cap reached") {
        Outcome::RoundCap { ranking } => {
            let seen: BTreeSet<ShipId> = ranking.iter().map(|s| s.ship).collect();
            assert_eq!(seen.len(), 6);
            for standing in ranking {
                assert_eq!(
                    standing.full_clues, 0,
                    "unissued clues added via learn must not count as full_clues"
                );
            }
        }
        other => panic!("expected Outcome::RoundCap, got {other:?}"),
    }
}
