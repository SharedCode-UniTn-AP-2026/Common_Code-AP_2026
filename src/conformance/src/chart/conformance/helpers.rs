use crate::{Chart, Outcome};
use clues::Clue;
use geometry::{Cell, Direction, Map, Terrain, visible};
use rand::RngExt;
use shared::{IslandId, Params, Round, Seed, ShipId};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use views::{Event, Report, ShipStatus, ShipView, SpectatorView};

/// All six valid [`ShipId`] values in corner order (`0..6`).
pub const ALL_SHIPS: [ShipId; 6] = [ShipId(0), ShipId(1), ShipId(2), ShipId(3), ShipId(4), ShipId(5)];

/// Generates a [`Chart`] with the given [`Params`], retrying across sequential seeds
/// until generation succeeds or `max_retries` is exhausted.
///
/// # Panics
///
/// Panics if generation still fails after `max_retries` attempts.
pub fn generate_with<C: Chart>(params: &Params, max_retries: u32) -> (Seed, C) {
    let mut rng = rand::rng();
    let mut seed: Seed = rng.random();

    for _ in 0..max_retries {
        if let Ok(chart) = C::generate(seed, params) {
            return (seed, chart);
        }
        seed = seed.wrapping_add(1);
    }

    panic!("Chart::generate failed after {max_retries} attempts for params {params:?}");
}

/// Checks whether two [`ShipView`] values represent identical observable ship state.
///
/// Compares every [`ShipId`] entry in `ship_position` and `ship_status`.
#[must_use]
pub fn ship_views_eq(a: &ShipView, b: &ShipView) -> bool {
    ALL_SHIPS
        .iter()
        .all(|&id| a.ship_position.get(id) == b.ship_position.get(id))
        && a.ship_status == b.ship_status
}

/// Checks whether two [`SpectatorView`] values represent identical complete state.
///
/// Compares `ship_position`, every ship's [`ShipView`] in `ship_views`, and `events`.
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

/// Captures a snapshot of a [`Chart`]'s observable state and verifies that two snapshots match.
///
/// # Panics
///
/// Panics if `round`, `outcome`, `weather_seed`, `spectator_view`, or any `view_for`
/// differs between `a` and `b`.
pub fn assert_charts_match<C: Chart>(a: &C, b: &C) {
    assert_eq!(a.round(), b.round(), "round mismatch");
    assert_eq!(a.outcome(), b.outcome(), "outcome mismatch");
    assert_eq!(a.weather_seed(), b.weather_seed(), "weather_seed mismatch");

    let sa = a.spectator_view();
    let sb = b.spectator_view();
    assert!(spectator_views_eq(&sa, &sb), "spectator_view mismatch");

    for id in ALL_SHIPS {
        assert_eq!(a.is_sunken(id), b.is_sunken(id), "is_sunken mismatch for {id:?}");
        match (a.view_for(id), b.view_for(id)) {
            (Some(va), Some(vb)) => assert!(ship_views_eq(&va, &vb), "view_for mismatch for {id:?}"),
            (None, None) => {}
            _ => panic!("view_for presence mismatch for {id:?}"),
        }
    }
}

/// Snapshot of state before a non-mutating operation, used to prove `validate` never mutates.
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
        let views = ALL_SHIPS.iter().map(|&id| chart.view_for(id)).collect();
        let sunken = [
            chart.is_sunken(ShipId(0)),
            chart.is_sunken(ShipId(1)),
            chart.is_sunken(ShipId(2)),
            chart.is_sunken(ShipId(3)),
            chart.is_sunken(ShipId(4)),
            chart.is_sunken(ShipId(5)),
        ];
        Self {
            round: chart.round(),
            weather_seed: chart.weather_seed(),
            outcome: chart.outcome(),
            spectator: chart.spectator_view(),
            views,
            sunken,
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
                (Some(before), Some(after)) => {
                    assert!(ship_views_eq(before, after), "view_for mutated for {id:?}");
                }
                (None, None) => {}
                _ => panic!("view_for presence mutated for {id:?}"),
            }
        }
    }
}

/// Verifies all structural invariants of a generated [`Map`] against [`Params`].
///
/// # Panics
///
/// Panics if any corner, connectivity, island separation, cliff separation, or count
/// invariant from the Main/Protocol documents is violated.
pub fn assert_map_invariants(map: &impl Map, params: &Params) {
    assert_eq!(map.radius(), params.archipelago_radius);
    assert_corners_clear(map, params.archipelago_radius);
    assert_clear_water_connected(map);
    assert_terrain_counts_and_separation(map, params);
}

fn assert_corners_clear(map: &impl Map, radius: u32) {
    let corners = map.corners();
    let origin = Cell { q: 0, r: 0 };
    let expected_dirs = [
        Direction::East,
        Direction::NorthEast,
        Direction::NorthWest,
        Direction::West,
        Direction::SouthWest,
        Direction::SouthEast,
    ];

    let mut corner_set = BTreeSet::new();
    for (i, &corner) in corners.iter().enumerate() {
        assert!(map.contains(corner), "corner {i} outside map");
        assert_eq!(corner.distance(origin), radius);
        assert!(corner_set.insert(corner), "duplicate corner {i}");

        if radius > 0 {
            let mut stepped = origin;
            for _ in 0..radius {
                stepped = stepped.neighbour(expected_dirs[i]);
            }
            assert_eq!(corner, stepped, "corner {i} does not match direction order");
        }

        assert_eq!(
            map.terrain(corner),
            Some(Terrain::Clear),
            "corner {corner:?} must be clear water"
        );
        for n in corner.neighbours() {
            if map.contains(n) {
                assert_eq!(
                    map.terrain(n),
                    Some(Terrain::Clear),
                    "corner neighbour {n:?} must be clear water"
                );
            }
        }
    }
}

fn assert_clear_water_connected(map: &impl Map) {
    let water_a: Vec<Cell> = map.water_cells().collect();
    let water_b: Vec<Cell> = map.water_cells().collect();
    assert_eq!(water_a, water_b, "water_cells iteration order must be deterministic");

    let clear_a: Vec<Cell> = map.clear_cells().collect();
    let clear_b: Vec<Cell> = map.clear_cells().collect();
    assert_eq!(clear_a, clear_b, "clear_cells iteration order must be deterministic");

    let clear_set: BTreeSet<Cell> = clear_a.iter().copied().collect();
    if clear_set.is_empty() {
        return;
    }

    let corners = map.corners();
    let mut visited = BTreeSet::new();
    let mut queue = VecDeque::new();
    visited.insert(corners[0]);
    queue.push_back(corners[0]);

    while let Some(cell) = queue.pop_front() {
        for n in cell.neighbours() {
            if clear_set.contains(&n) && visited.insert(n) {
                queue.push_back(n);
            }
        }
    }
    assert_eq!(
        visited.len(),
        clear_set.len(),
        "clear water must be a single connected component"
    );
}

fn assert_terrain_counts_and_separation(map: &impl Map, params: &Params) {
    let origin = Cell { q: 0, r: 0 };
    let mut islands: BTreeMap<IslandId, Vec<Cell>> = BTreeMap::new();
    let mut cliff_count: u16 = 0;
    let mut rock_count: u16 = 0;

    for cell in Cell::disc(origin, map.radius()) {
        assert!(map.contains(cell));
        match map.terrain(cell) {
            Some(Terrain::Clear) => {}
            Some(Terrain::Rock) => rock_count = rock_count.saturating_add(1),
            Some(Terrain::Cliff) => {
                cliff_count = cliff_count.saturating_add(1);
                for n in cell.neighbours() {
                    assert!(
                        !matches!(map.terrain(n), Some(Terrain::Island(_))),
                        "cliff at {cell:?} touches island footprint at {n:?}"
                    );
                }
            }
            Some(Terrain::Island(id)) => {
                islands.entry(id).or_default().push(cell);
                for n in cell.neighbours() {
                    if let Some(Terrain::Island(other_id)) = map.terrain(n) {
                        assert_eq!(
                            id, other_id,
                            "distinct islands {id:?} and {other_id:?} touch at {cell:?}/{n:?}"
                        );
                    }
                }
            }
            None => panic!("cell {cell:?} inside radius returned None terrain"),
        }
    }

    assert_eq!(islands.len(), usize::from(params.island_count), "island count mismatch");
    assert_eq!(cliff_count, params.cliff_count, "cliff count mismatch");
    assert_eq!(rock_count, params.rock_count, "rock count mismatch");

    for (id, cells) in &islands {
        let cell_set: BTreeSet<Cell> = cells.iter().copied().collect();
        let mut visited = BTreeSet::new();
        let mut queue = VecDeque::new();
        visited.insert(cells[0]);
        queue.push_back(cells[0]);
        while let Some(c) = queue.pop_front() {
            for n in c.neighbours() {
                if cell_set.contains(&n) && visited.insert(n) {
                    queue.push_back(n);
                }
            }
        }
        assert_eq!(visited.len(), cell_set.len(), "island {id:?} footprint is disconnected");
    }
}

/// Verifies that every afloat ship's [`ShipView`] matches `spectator_view` and leaks no
/// out-of-sight rival positions.
///
/// # Panics
///
/// Panics if a ship sees a rival outside `visible()` (for itself and any ally), fails
/// to see a visible rival, or has inconsistent self state.
pub fn assert_views_consistent<C: Chart>(chart: &C) {
    let map = chart.map();
    let params = chart.params();
    let sv = chart.spectator_view();

    let mut actual_positions: BTreeMap<ShipId, Option<Cell>> = BTreeMap::new();
    for &id in &ALL_SHIPS {
        actual_positions.insert(id, *sv.ship_position.get(id));
    }

    for &viewer in &ALL_SHIPS {
        let view_opt = chart.view_for(viewer);
        if chart.is_sunken(viewer) {
            if let Some(view) = view_opt {
                assert!(
                    matches!(view.ship_status, ShipStatus::Sunk { .. }),
                    "sunk ship {viewer:?} has Afloat view_for"
                );
            }
            continue;
        }

        let view = view_opt.expect("afloat ship must have Some(ShipView)");
        let (own_pos, ally_id) = match &view.ship_status {
            ShipStatus::Afloat {
                position, hull, ally, ..
            } => {
                assert!(
                    *hull > 0 && *hull <= params.hull_strength,
                    "afloat ship {viewer:?} has invalid hull {hull}"
                );
                assert!(map.is_water(*position), "ship {viewer:?} on non-water cell");
                assert_eq!(
                    actual_positions[&viewer],
                    Some(*position),
                    "ship {viewer:?} position disagrees with spectator_view"
                );
                (*position, *ally)
            }
            ShipStatus::Sunk { .. } => panic!("afloat ship {viewer:?} has Sunk status"),
        };

        let ally_pos = ally_id.and_then(|a| actual_positions.get(&a).copied().flatten());

        for &target in &ALL_SHIPS {
            let reported = *view.ship_position.get(target);
            let actual = actual_positions[&target];
            let can_see = match actual {
                Some(t_pos) => {
                    target == viewer
                        || visible(map, own_pos, t_pos, params.vision_range)
                        || ally_pos.is_some_and(|ap| visible(map, ap, t_pos, params.vision_range))
                }
                None => false,
            };

            if can_see {
                assert_eq!(reported, actual, "{viewer:?} should see {target:?} at {actual:?}");
            } else {
                assert_eq!(reported, None, "{viewer:?} leaked hidden position of {target:?}");
            }
        }
    }
}

/// Checks that [`Report`] recipients emitted by `advance_round` respect visibility and
/// broadcast rules.
///
/// # Panics
///
/// Panics if a report leaks an event to a ship outside its permitted recipients.
pub fn assert_reports_no_leak<C: Chart>(chart: &C, reports: &[Report]) {
    let map = chart.map();
    let params = chart.params();
    let sv = chart.spectator_view();

    for report in reports {
        match &report.event {
            Event::Declared { .. } | Event::AllianceFormed { .. } | Event::AllianceBroken { .. } => {
                for &id in &ALL_SHIPS {
                    if !chart.is_sunken(id) {
                        assert!(
                            report.to.contains(&id),
                            "global event {:?} missing afloat ship {id:?}",
                            report.event
                        );
                    }
                }
            }
            Event::Fired { target, .. } => {
                assert!(
                    report.to.contains(target) || chart.is_sunken(*target),
                    "victim {target:?} must receive Fired"
                );
                if let Some(target_pos) = *sv.ship_position.get(*target) {
                    for &id in &report.to {
                        if id != *target && !chart.is_sunken(id) {
                            let viewer_pos = (*sv.ship_position.get(id)).expect("afloat recipient must have position");
                            assert!(
                                visible(map, viewer_pos, target_pos, params.vision_range),
                                "Fired leaked to {id:?} which cannot see {target:?}"
                            );
                        }
                    }
                }
            }
            Event::Hit { .. }
            | Event::Missed { .. }
            | Event::Inherited { .. }
            | Event::Moored { .. }
            | Event::Repaired { .. }
            | Event::Visitors { .. }
            | Event::Answered { .. } => {
                assert!(
                    report.to.len() <= 1,
                    "private event {:?} sent to multiple ships: {:?}",
                    report.event,
                    report.to
                );
            }
            _ => {}
        }
    }
}

/// Builds a dummy true [`Clue`] guaranteed to hold for every cell inside `map_radius`.
#[must_use]
pub fn universal_true_clue(map_radius: u32) -> Clue {
    Clue::Within {
        centre: Cell { q: 0, r: 0 },
        radius: map_radius.saturating_add(1),
    }
}
