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

/// Checks the [`Map`] returned by [`Chart::map`] against **Main 2.1**, **Main 2.3** (steps 3–6),
/// **Main 5.1**, **Protocol 2.2** and **Protocol 2.4**.
///
/// Passing guarantees, for each sample [`Params`]: every cell of the hexagon has a terrain; the
/// radius and the island, cliff and rock counts are the requested ones; the six corners are on the
/// rim in direction order, and they and their neighbours are clear water; clear water is connected;
/// islands do not touch each other or a cliff; each island footprint is connected and has one to three
/// cells.
///
/// # Panics
///
/// Panics on the first of those properties that does not hold, or if generation fails for 100
/// random seeds.
pub fn map<C: Chart>() {
    for params in sample_params() {
        let (_, chart) = generate_with::<C>(&params);
        let map = chart.map();
        let terrain = terrain_of_all_cells(map);

        has_requested_radius(map, &params);
        corners_lie_on_the_rim_in_order(map);
        corners_and_their_neighbours_are_clear(map);
        clear_water_is_connected(map);
        has_requested_island_count(&terrain, &params);
        has_requested_cliff_count(&terrain, &params);
        has_requested_rock_count(&terrain, &params);
        cliffs_do_not_touch_islands(map, &terrain);
        islands_do_not_touch_each_other(map, &terrain);
        island_footprints_are_connected(&terrain);
        island_footprints_are_small(&terrain);
    }
}

/// Terrain of every cell inside the map radius.
///
/// **Protocol 2.4**: every cell inside the hexagon is one of four kinds. Panics if one has no terrain.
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

/// **Main 2.1**: the sea is every cell no further than `archipelago_radius` from the origin.
///
/// Panics unless the map radius equals `params.archipelago_radius`.
fn has_requested_radius(map: &impl Map, params: &Params) {
    assert_eq!(map.radius(), params.archipelago_radius);
}

/// **Protocol 2.2**: corner `i` is the cell at distance `archipelago_radius` along direction `i`.
///
/// Panics unless the six corners are distinct map cells at distance `radius`, in direction order.
fn corners_lie_on_the_rim_in_order(map: &impl Map) {
    let radius = map.radius();
    let corners = map.corners();
    let distinct: BTreeSet<Cell> = corners.iter().copied().collect();
    assert_eq!(distinct.len(), corners.len(), "duplicate corner");

    for (i, &corner) in corners.iter().enumerate() {
        assert!(map.contains(corner), "corner {i} outside map");
        assert_eq!(corner.distance(ORIGIN), radius);
        let walked = (0..radius).fold(ORIGIN, |cell, _| cell.neighbour(CORNER_DIRECTIONS[i]));
        assert_eq!(corner, walked, "corner {i} does not match direction order");
    }
}

/// **Main 2.3** steps 3–5 and **Main 5.1**: no footprint, cliff or rock occupies or touches a corner.
///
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

/// **Main 2.3** step 6: the water is connected by clear water alone.
///
/// Panics unless all clear water is reachable from the first corner through clear water alone.
fn clear_water_is_connected(map: &impl Map) {
    let clear: BTreeSet<Cell> = map.clear_cells().collect();
    assert_eq!(
        reachable_count(map.corners()[0], &clear),
        clear.len(),
        "clear water must be a single connected component"
    );
}

/// **Main 2.3** step 3: place `island_count` Islands.
///
/// Panics unless the number of islands equals `params.island_count`.
fn has_requested_island_count(terrain: &[(Cell, Terrain)], params: &Params) {
    assert_eq!(
        island_footprints(terrain).len(),
        usize::from(params.island_count),
        "island count mismatch"
    );
}

/// **Main 2.3** step 4: place `cliff_count` cliffs.
///
/// Panics unless the number of cliff cells equals `params.cliff_count`.
fn has_requested_cliff_count(terrain: &[(Cell, Terrain)], params: &Params) {
    let cliffs = terrain.iter().filter(|(_, t)| *t == Terrain::Cliff).count();
    assert_eq!(cliffs, usize::from(params.cliff_count), "cliff count mismatch");
}

/// **Main 2.3** step 5: place `rock_count` rocks.
///
/// Panics unless the number of rock cells equals `params.rock_count`.
fn has_requested_rock_count(terrain: &[(Cell, Terrain)], params: &Params) {
    let rocks = terrain.iter().filter(|(_, t)| *t == Terrain::Rock).count();
    assert_eq!(rocks, usize::from(params.rock_count), "rock count mismatch");
}

/// **Main 2.3** step 4: a cliff may not touch an Island's footprint.
///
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

/// **Main 2.3** step 3: footprints must not touch one another.
///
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

/// **Main 2.3** step 3: each Island occupies a connected footprint.
///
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

/// **Main 2.3** step 3 wants a small footprint, and **Main 10.2** gives its size: one to three cells.
///
/// Panics if any island has more than three cells.
fn island_footprints_are_small(terrain: &[(Cell, Terrain)]) {
    for (id, cells) in island_footprints(terrain) {
        assert!(
            cells.len() <= 3,
            "island {id:?} has {} cells, at most 3 allowed",
            cells.len()
        );
    }
}
