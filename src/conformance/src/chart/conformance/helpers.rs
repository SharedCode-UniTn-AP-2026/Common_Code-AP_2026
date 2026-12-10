//! Helpers shared by two or more conformance tests.
//!
//! A helper used by a single test lives in that test's file instead.
use crate::Chart;
use geometry::{Cell, Map, visible};
use messages::messages::info_types::Action;
use messages::messages::info_types::Outcome;
use rand::RngExt;
use shared::{Params, Round, Seed, ShipId};
use std::collections::BTreeMap;
use views::{Event, Report, ShipStatus, ShipView, SpectatorView};

/// All six valid [`ShipId`] values in corner order (`0..6`).
pub const ALL_SHIPS: [ShipId; 6] = [ShipId(0), ShipId(1), ShipId(2), ShipId(3), ShipId(4), ShipId(5)];

/// Real positions of every ship, taken from the spectator view (`None` once sunk).
type Positions = BTreeMap<ShipId, Option<Cell>>;

/// A few valid [`Params`] covering the default, no obstacles, and a small crowded sea.
#[must_use]
pub fn sample_params() -> [Params; 3] {
    [
        Params::default(),
        Params::default().with_cliff_count(0).with_rock_count(0),
        Params::default()
            .with_archipelago_radius(6)
            .with_vision_range(3)
            .with_island_count(2)
            .with_cliff_count(0)
            .with_rock_count(2),
    ]
}

/// Maximum number of seeds [`generate_with`] tries before giving up.
const MAX_RETRIES: u32 = 10_000;

/// Generates a [`Chart`] with the given [`Params`], retrying across sequential seeds
/// until generation succeeds or [`MAX_RETRIES`] is exhausted.
///
/// # Panics
///
/// Panics if generation still fails after [`MAX_RETRIES`] attempts.
pub fn generate_with<C: Chart>(params: &Params) -> (Seed, C) {
    let mut seed: Seed = rand::rng().random();

    for _ in 0..MAX_RETRIES {
        if let Ok(chart) = C::generate(seed, params) {
            return (seed, chart);
        }
        seed = seed.wrapping_add(1);
    }

    panic!("Chart::generate failed after {MAX_RETRIES} attempts for params {params:?}");
}

/// Validates and applies [`Action::Hold`] for every ship.
///
/// # Panics
///
/// Panics if `Hold` is rejected for any ship.
pub fn hold_all<C: Chart>(chart: &mut C) {
    for id in ALL_SHIPS {
        let hold = chart.validate(id, &Action::Hold).expect("Hold is valid");
        chart.apply(hold);
    }
}

/// Plays one round where every ship holds, and returns the resulting reports.
///
/// # Panics
///
/// Panics if `Hold` is rejected for any ship.
pub fn hold_round<C: Chart>(chart: &mut C) -> Vec<Report> {
    hold_all(chart);
    chart.advance_round()
}

/// Plays `rounds` rounds where every ship holds.
///
/// # Panics
///
/// Panics if `Hold` is rejected for any ship.
pub fn hold_rounds<C: Chart>(chart: &mut C, rounds: Round) {
    for _ in 0..rounds {
        hold_round(chart);
    }
}

/// Checks whether two [`ShipView`] values represent identical observable ship state.
#[must_use]
pub fn ship_views_eq(a: &ShipView, b: &ShipView) -> bool {
    ALL_SHIPS
        .iter()
        .all(|&id| a.ship_position.get(id) == b.ship_position.get(id))
        && a.ship_status == b.ship_status
}

/// Checks whether two [`SpectatorView`] values represent identical complete state.
#[must_use]
pub fn spectator_views_eq(a: &SpectatorView, b: &SpectatorView) -> bool {
    let positions_eq = ALL_SHIPS
        .iter()
        .all(|&id| a.ship_position.get(id) == b.ship_position.get(id));

    let views_eq = ALL_SHIPS
        .iter()
        .all(|&id| match (a.ship_views.get(id), b.ship_views.get(id)) {
            (Some(va), Some(vb)) => ship_views_eq(va, vb),
            (None, None) => true,
            _ => false,
        });

    positions_eq && views_eq && a.events == b.events
}

/// Panics unless `a` and `b` expose the same round, outcome, weather seed, spectator view,
/// sunken flags and per-ship views.
///
/// # Panics
///
/// Panics on the first observable difference between `a` and `b`.
pub fn assert_charts_match<C: Chart>(a: &C, b: &C) {
    assert_eq!(a.round(), b.round(), "round mismatch");
    assert_eq!(a.outcome(), b.outcome(), "outcome mismatch");
    assert_eq!(a.weather_seed(), b.weather_seed(), "weather_seed mismatch");
    assert!(
        spectator_views_eq(&a.spectator_view(), &b.spectator_view()),
        "spectator_view mismatch"
    );

    for id in ALL_SHIPS {
        assert_eq!(a.is_sunken(id), b.is_sunken(id), "is_sunken mismatch for {id:?}");
        match (a.view_for(id), b.view_for(id)) {
            (Some(va), Some(vb)) => assert!(ship_views_eq(&va, &vb), "view_for mismatch for {id:?}"),
            (None, None) => {}
            _ => panic!("view_for presence mismatch for {id:?}"),
        }
    }
}

/// Snapshot of observable state, used to prove that an operation did not mutate the [`Chart`].
pub struct ChartSnapshot {
    round: Round,
    weather_seed: Seed,
    outcome: Option<Outcome>,
    spectator: SpectatorView,
    views: Vec<Option<ShipView>>,
    sunken: [bool; 6],
}

impl ChartSnapshot {
    /// Captures the current observable state of `chart`.
    #[must_use]
    pub fn capture<C: Chart>(chart: &C) -> Self {
        Self {
            round: chart.round(),
            weather_seed: chart.weather_seed(),
            outcome: chart.outcome(),
            spectator: chart.spectator_view(),
            views: ALL_SHIPS.iter().map(|&id| chart.view_for(id)).collect(),
            sunken: ALL_SHIPS.map(|id| chart.is_sunken(id)),
        }
    }

    /// Asserts that `chart` still matches this snapshot exactly.
    ///
    /// # Panics
    ///
    /// Panics if any field of `chart` changed since `capture`.
    pub fn assert_unchanged<C: Chart>(&self, chart: &C) {
        assert_eq!(self.round, chart.round(), "round mutated");
        assert_eq!(self.weather_seed, chart.weather_seed(), "weather_seed mutated");
        assert_eq!(self.outcome, chart.outcome(), "outcome mutated");
        assert!(
            spectator_views_eq(&self.spectator, &chart.spectator_view()),
            "spectator_view mutated"
        );
        for (idx, &id) in ALL_SHIPS.iter().enumerate() {
            assert_eq!(self.sunken[idx], chart.is_sunken(id), "is_sunken mutated for {id:?}");
            match (&self.views[idx], &chart.view_for(id)) {
                (Some(before), Some(after)) => assert!(ship_views_eq(before, after), "view_for mutated for {id:?}"),
                (None, None) => {}
                _ => panic!("view_for presence mutated for {id:?}"),
            }
        }
    }
}

/// Verifies that every ship's [`ShipView`] matches `spectator_view` and leaks no
/// out-of-sight rival positions.
///
/// # Panics
///
/// Panics if a ship sees a rival outside `visible()` (for itself and any ally), fails
/// to see a visible rival, or has inconsistent self state.
pub fn assert_views_consistent<C: Chart>(chart: &C) {
    let positions = actual_positions(chart);

    for &viewer in &ALL_SHIPS {
        if chart.is_sunken(viewer) {
            assert_sunk_view(chart, viewer);
        } else {
            assert_afloat_view(chart, viewer, &positions);
        }
    }
}

/// Collects every ship's real position from the spectator view.
fn actual_positions<C: Chart>(chart: &C) -> Positions {
    let sv = chart.spectator_view();
    ALL_SHIPS.iter().map(|&id| (id, *sv.ship_position.get(id))).collect()
}

/// Panics if a sunken ship is still reported as afloat.
fn assert_sunk_view<C: Chart>(chart: &C, viewer: ShipId) {
    if let Some(view) = chart.view_for(viewer) {
        assert!(
            matches!(view.ship_status, ShipStatus::Sunk { .. }),
            "sunk ship {viewer:?} has Afloat view_for"
        );
    }
}

/// Panics if an afloat ship's own state or its view of the other ships is wrong.
fn assert_afloat_view<C: Chart>(chart: &C, viewer: ShipId, positions: &Positions) {
    let view = chart.view_for(viewer).expect("afloat ship must have Some(ShipView)");
    let (own_pos, ally) = assert_own_status(chart, viewer, &view, positions);
    let ally_pos = ally.and_then(|a| positions.get(&a).copied().flatten());

    for &target in &ALL_SHIPS {
        let actual = positions[&target];
        let can_see = actual.is_some_and(|t_pos| {
            target == viewer
                || visible(chart.map(), own_pos, t_pos, chart.params().vision_range)
                || ally_pos.is_some_and(|ap| visible(chart.map(), ap, t_pos, chart.params().vision_range))
        });
        let reported = *view.ship_position.get(target);

        if can_see {
            assert_eq!(reported, actual, "{viewer:?} should see {target:?} at {actual:?}");
        } else {
            assert_eq!(reported, None, "{viewer:?} leaked hidden position of {target:?}");
        }
    }
}

/// Panics if the ship's own status is invalid; returns its position and ally.
fn assert_own_status<C: Chart>(
    chart: &C,
    viewer: ShipId,
    view: &ShipView,
    positions: &Positions,
) -> (Cell, Option<ShipId>) {
    let ShipStatus::Afloat {
        position, hull, ally, ..
    } = &view.ship_status
    else {
        panic!("afloat ship {viewer:?} has Sunk status");
    };

    assert!(
        *hull > 0 && *hull <= chart.params().hull_strength,
        "afloat ship {viewer:?} has invalid hull {hull}"
    );
    assert!(chart.map().is_water(*position), "ship {viewer:?} on non-water cell");
    assert_eq!(
        positions[&viewer],
        Some(*position),
        "ship {viewer:?} position disagrees with spectator_view"
    );
    (*position, *ally)
}

/// Checks that [`Report`] recipients emitted by `advance_round` respect visibility and
/// broadcast rules.
///
/// # Panics
///
/// Panics if a report leaks an event to a ship outside its permitted recipients.
pub fn assert_reports_no_leak<C: Chart>(chart: &C, reports: &[Report]) {
    for report in reports {
        match &report.event {
            Event::Declared { .. } | Event::AllianceFormed { .. } | Event::AllianceBroken { .. } => {
                assert_reaches_afloat_ships(chart, report);
            }
            Event::Fired { target, .. } => assert_fired_recipients(chart, report, *target),
            Event::Hit { .. }
            | Event::Missed { .. }
            | Event::Inherited { .. }
            | Event::Moored { .. }
            | Event::Repaired { .. }
            | Event::Visitors { .. }
            | Event::Answered { .. } => assert_single_recipient(report),
            _ => {}
        }
    }
}

/// Panics if a global event misses an afloat ship.
fn assert_reaches_afloat_ships<C: Chart>(chart: &C, report: &Report) {
    for &id in &ALL_SHIPS {
        assert!(
            chart.is_sunken(id) || report.to.contains(&id),
            "global event {:?} missing afloat ship {id:?}",
            report.event
        );
    }
}

/// Panics unless `target` is told about being fired upon and only ships that can see it are told too.
fn assert_fired_recipients<C: Chart>(chart: &C, report: &Report, target: ShipId) {
    assert!(
        report.to.contains(&target) || chart.is_sunken(target),
        "victim {target:?} must receive Fired"
    );

    let positions = actual_positions(chart);
    let Some(target_pos) = positions[&target] else {
        return;
    };
    for &id in report.to.iter().filter(|&&id| id != target && !chart.is_sunken(id)) {
        let viewer_pos = positions[&id].expect("afloat recipient must have position");
        assert!(
            visible(chart.map(), viewer_pos, target_pos, chart.params().vision_range),
            "Fired leaked to {id:?} which cannot see {target:?}"
        );
    }
}

/// Panics if a private event went to more than one ship.
fn assert_single_recipient(report: &Report) {
    assert!(
        report.to.len() <= 1,
        "private event {:?} sent to multiple ships: {:?}",
        report.event,
        report.to
    );
}
