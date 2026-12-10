use super::helpers::{generate_with, sample_params};
use crate::Chart;
use geometry::{Cell, Direction, Map, Terrain};
use shared::{IslandId, Params};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// Corner directions, in the order the corners are numbered.
const CORNER_DIRECTIONS: [Direction; 6] = [
    Direction::East,
    Direction::NorthEast,
    Direction::NorthWest,
    Direction::West,
    Direction::SouthWest,
    Direction::SouthEast,
];

const ORIGIN: Cell = Cell { q: 0, r: 0 };

/// Verifies the [`Map`] returned by [`Chart::map`]: radius, corners, clear-water connectivity,
/// terrain counts and separation.
///
/// # Panics
///
/// Panics if the map violates any structural invariant from the Main/Protocol documents.
pub fn map<C: Chart>() {
    for params in sample_params() {
        let (_, chart) = generate_with::<C>(&params, 10_000);
        let map = chart.map();
        let terrain = terrain_of_all_cells(map);

        has_requested_radius(map, &params);
        corners_lie_on_the_rim_in_order(map);
        corners_and_their_neighbours_are_clear(map);
        water_iteration_is_deterministic(map);
        clear_water_is_connected(map);
        has_requested_island_count(&terrain, &params);
        has_requested_cliff_count(&terrain, &params);
        has_requested_rock_count(&terrain, &params);
        cliffs_do_not_touch_islands(map, &terrain);
        islands_do_not_touch_each_other(map, &terrain);
        island_footprints_are_connected(&terrain);
    }
}

/// Terrain of every cell inside the map radius; panics if a cell inside is not on the map.
fn terrain_of_all_cells(map: &impl Map) -> Vec<(Cell, Terrain)> {
    Cell::disc(ORIGIN, map.radius())
        .map(|cell| {
            let terrain = map
                .terrain(cell)
                .unwrap_or_else(|| panic!("cell {cell:?} inside radius returned None terrain"));
            (cell, terrain)
        })
        .collect()
}

/// Footprint of each island, keyed by id.
fn island_footprints(terrain: &[(Cell, Terrain)]) -> BTreeMap<IslandId, BTreeSet<Cell>> {
    let mut islands: BTreeMap<IslandId, BTreeSet<Cell>> = BTreeMap::new();
    for &(cell, t) in terrain {
        if let Terrain::Island(id) = t {
            islands.entry(id).or_default().insert(cell);
        }
    }
    islands
}

/// Number of cells reachable from `start` by stepping only through `allowed` cells.
fn reachable_count(start: Cell, allowed: &BTreeSet<Cell>) -> usize {
    let mut visited = BTreeSet::from([start]);
    let mut queue = VecDeque::from([start]);
    while let Some(cell) = queue.pop_front() {
        for n in cell.neighbours() {
            if allowed.contains(&n) && visited.insert(n) {
                queue.push_back(n);
            }
        }
    }
    visited.len()
}

/// Panics unless the map radius equals `params.archipelago_radius`.
fn has_requested_radius(map: &impl Map, params: &Params) {
    assert_eq!(map.radius(), params.archipelago_radius);
}

/// Panics unless the six corners are distinct map cells at distance `radius`, in direction order.
fn corners_lie_on_the_rim_in_order(map: &impl Map) {
    let radius = map.radius();
    let corners = map.corners();
    let distinct: BTreeSet<Cell> = corners.iter().copied().collect();
    assert_eq!(distinct.len(), corners.len(), "duplicate corner");

    for (i, &corner) in corners.iter().enumerate() {
        assert!(map.contains(corner), "corner {i} outside map");
        assert_eq!(corner.distance(ORIGIN), radius);
        if radius > 0 {
            let walked = (0..radius).fold(ORIGIN, |cell, _| cell.neighbour(CORNER_DIRECTIONS[i]));
            assert_eq!(corner, walked, "corner {i} does not match direction order");
        }
    }
}

/// Panics unless every corner and each of its on-map neighbours is clear water.
fn corners_and_their_neighbours_are_clear(map: &impl Map) {
    for corner in map.corners() {
        assert_eq!(
            map.terrain(corner),
            Some(Terrain::Clear),
            "corner {corner:?} must be clear water"
        );
        for n in corner.neighbours().into_iter().filter(|&n| map.contains(n)) {
            assert_eq!(
                map.terrain(n),
                Some(Terrain::Clear),
                "corner neighbour {n:?} must be clear water"
            );
        }
    }
}

/// Panics if `water_cells` or `clear_cells` yield a different order on a second pass.
fn water_iteration_is_deterministic(map: &impl Map) {
    assert!(
        map.water_cells().eq(map.water_cells()),
        "water_cells iteration order must be deterministic"
    );
    assert!(
        map.clear_cells().eq(map.clear_cells()),
        "clear_cells iteration order must be deterministic"
    );
}

/// Panics unless all clear water is reachable from the first corner through clear water alone.
fn clear_water_is_connected(map: &impl Map) {
    let clear: BTreeSet<Cell> = map.clear_cells().collect();
    if clear.is_empty() {
        return;
    }
    assert_eq!(
        reachable_count(map.corners()[0], &clear),
        clear.len(),
        "clear water must be a single connected component"
    );
}

/// Panics unless the number of islands equals `params.island_count`.
fn has_requested_island_count(terrain: &[(Cell, Terrain)], params: &Params) {
    assert_eq!(
        island_footprints(terrain).len(),
        usize::from(params.island_count),
        "island count mismatch"
    );
}

/// Panics unless the number of cliff cells equals `params.cliff_count`.
fn has_requested_cliff_count(terrain: &[(Cell, Terrain)], params: &Params) {
    let cliffs = terrain.iter().filter(|(_, t)| *t == Terrain::Cliff).count();
    assert_eq!(cliffs, usize::from(params.cliff_count), "cliff count mismatch");
}

/// Panics unless the number of rock cells equals `params.rock_count`.
fn has_requested_rock_count(terrain: &[(Cell, Terrain)], params: &Params) {
    let rocks = terrain.iter().filter(|(_, t)| *t == Terrain::Rock).count();
    assert_eq!(rocks, usize::from(params.rock_count), "rock count mismatch");
}

/// Panics if a cliff is adjacent to an island cell.
fn cliffs_do_not_touch_islands(map: &impl Map, terrain: &[(Cell, Terrain)]) {
    for &(cell, _) in terrain.iter().filter(|(_, t)| *t == Terrain::Cliff) {
        for n in cell.neighbours() {
            assert!(
                !matches!(map.terrain(n), Some(Terrain::Island(_))),
                "cliff at {cell:?} touches island footprint at {n:?}"
            );
        }
    }
}

/// Panics if two distinct islands are adjacent.
fn islands_do_not_touch_each_other(map: &impl Map, terrain: &[(Cell, Terrain)]) {
    for &(cell, t) in terrain {
        let Terrain::Island(id) = t else { continue };
        for n in cell.neighbours() {
            if let Some(Terrain::Island(other)) = map.terrain(n) {
                assert_eq!(
                    id, other,
                    "distinct islands {id:?} and {other:?} touch at {cell:?}/{n:?}"
                );
            }
        }
    }
}

/// Panics if any island's footprint is split into disconnected pieces.
fn island_footprints_are_connected(terrain: &[(Cell, Terrain)]) {
    for (id, cells) in island_footprints(terrain) {
        let start = *cells.first().expect("island footprint is never empty");
        assert_eq!(
            reachable_count(start, &cells),
            cells.len(),
            "island {id:?} footprint is disconnected"
        );
    }
}
