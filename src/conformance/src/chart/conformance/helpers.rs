//! Helpers shared by two or more conformance tests.
//!
//! A helper used by a single test lives in that test's file instead.
use crate::{Chart, GenError};
use clues::Clue;
use geometry::{Cell, Map, Terrain, visible};
use messages::messages::info_types::Action;
use messages::messages::info_types::Outcome;
use rand::RngExt;
use shared::{IslandId, Params, Round, Seed, ShipId};
use std::any::type_name;
use std::collections::{BTreeMap, BTreeSet};
use views::{Report, ShipStatus, ShipView, SpectatorView};
use wind::wind_at;

/// All six valid [`ShipId`] values in corner order (`0..6`).
pub const ALL_SHIPS: [ShipId; 6] = [ShipId(0), ShipId(1), ShipId(2), ShipId(3), ShipId(4), ShipId(5)];

/// Real positions of every ship, taken from the spectator view (`None` once sunk).
pub type Positions = BTreeMap<ShipId, Option<Cell>>;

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

/// Maximum number of fresh seeds [`generate_with`] tries before giving up.
///
/// Kept low because a conforming [`Chart`] already retries internally (**Main 2.3**, steps 6, 7 and 9).
const MAX_ATTEMPTS: u32 = 1000;

/// Calls [`Chart::generate`] after writing `seed`, the [`Chart`] type and `params` to stderr.
///
/// The test harness captures stderr and shows it only for a failing test, so a failure shows the
/// seed of every world generated before it; the last such line belongs to the world that failed.
/// Rebuild that world with `C::generate(seed, &params)`.
pub fn generate_reported<C: Chart>(seed: Seed, params: &Params) -> Result<C, GenError> {
    eprintln!(
        "[conformance] {}::generate(seed = {seed}, params = {params:?})",
        type_name::<C>()
    );
    C::generate(seed, params)
}

/// Generates a [`Chart`] with the given [`Params`], trying fresh random seeds until generation
/// succeeds or [`MAX_ATTEMPTS`] is exhausted. Every seed tried is reported by [`generate_reported`].
///
/// # Panics
///
/// Panics if generation fails for all [`MAX_ATTEMPTS`] seeds.
pub fn generate_with<C: Chart>(params: &Params) -> (Seed, C) {
    for _ in 0..MAX_ATTEMPTS {
        let seed: Seed = rand::rng().random();
        if let Ok(chart) = generate_reported::<C>(seed, params) {
            return (seed, chart);
        }
    }

    panic!("Chart::generate failed for {MAX_ATTEMPTS} random seeds with params {params:?}");
}

/// A small sea where ships meet within a few rounds: two islands, two rocks and no cliff.
///
/// The round cap leaves [`sail`] room to wait for the wind before every single step.
#[must_use]
pub fn small_sea() -> Params {
    Params::default()
        .with_archipelago_radius(6)
        .with_vision_range(3)
        .with_island_count(2)
        .with_cliff_count(0)
        .with_rock_count(2)
        .with_round_cap(10_000)
}

/// Validates `action` for `ship` and applies it right away, as **Protocol 7.2** requires.
///
/// # Panics
///
/// Panics if the action is rejected.
pub fn act<C: Chart>(chart: &mut C, ship: ShipId, action: Action) {
    let round = chart.round();
    let valid = chart
        .validate(ship, &action)
        .unwrap_or_else(|err| panic!("round {round}: {ship:?} must be able to play {action:?}, got {err:?}"));
    chart.apply(valid);
}

/// Plays one whole round and returns its reports: the listed `actions` in order, then `Hold` for
/// every other ship still afloat, then `advance_round`.
///
/// # Panics
///
/// Panics if any of those actions is rejected.
pub fn play_round<C: Chart>(chart: &mut C, actions: &[(ShipId, Action)]) -> Vec<Report> {
    for &(ship, action) in actions {
        act(chart, ship, action);
    }
    for id in ALL_SHIPS {
        if !chart.is_sunken(id) && actions.iter().all(|&(ship, _)| ship != id) {
            act(chart, id, Action::Hold);
        }
    }
    chart.advance_round()
}

/// Plays one round where every ship holds, and returns the resulting reports.
///
/// # Panics
///
/// Panics if `Hold` is rejected for any ship.
pub fn hold_round<C: Chart>(chart: &mut C) -> Vec<Report> {
    play_round(chart, &[])
}

/// Whether sailing from `from` to its neighbour `to` goes directly into the wind of the current
/// round, the one course **Main 2.4** shuts.
#[must_use]
pub fn is_upwind<C: Chart>(chart: &C, from: Cell, to: Cell) -> bool {
    to.neighbour(wind_at(chart.weather_seed(), chart.round())) == from
}

/// Sails `ship` to the nearest cell accepted by `goal` while every other ship holds, and returns
/// that cell. Returns at once, playing no round, if the ship is already on such a cell.
///
/// The route crosses clear, free water only; a rock is entered only if `goal` accepts it. When the
/// wind shuts the next step the ship holds: the wind takes every direction within sixty rounds
/// (**Main 2.4**), so the cap of [`small_sea`] is always enough.
///
/// # Panics
///
/// Panics if no route exists, if the round cap is reached, if the ship is sunk, or if a legal
/// action is rejected.
pub fn sail<C: Chart>(chart: &mut C, ship: ShipId, goal: impl Fn(Cell) -> bool) -> Cell {
    // Counted here, not read from the chart: one that never advances its round must fail, not hang.
    for _ in 1..chart.params().round_cap {
        let from = position(chart, ship);
        if goal(from) {
            return from;
        }
        let next = next_step(chart, from, &goal);
        let action = if is_upwind(chart, from, next) {
            Action::Hold
        } else {
            Action::Move { to: next }
        };
        play_round(chart, &[(ship, action)]);
    }
    panic!("{ship:?} did not reach its goal before the round cap");
}

/// First cell of a shortest route from `from` to a cell accepted by `goal`, preferring one the
/// wind leaves open.
///
/// # Panics
///
/// Panics if no route over clear, free water exists.
fn next_step<C: Chart>(chart: &C, from: Cell, goal: impl Fn(Cell) -> bool) -> Cell {
    let map = chart.map();
    let taken: Vec<Cell> = actual_positions(chart).into_values().flatten().collect();
    let mut frontier: Vec<Cell> = map
        .water_cells()
        .filter(|cell| goal(*cell) && !taken.contains(cell))
        .collect();
    let mut seen: BTreeSet<Cell> = frontier.iter().copied().collect();

    // Breadth first from the goal: the first layer touching `from` holds every best next step.
    while !frontier.is_empty() {
        let mut steps = frontier.iter().copied().filter(|cell| cell.distance(from) == 1);
        if let Some(first) = steps.next() {
            return std::iter::once(first)
                .chain(steps)
                .find(|&to| !is_upwind(chart, from, to))
                .unwrap_or(first);
        }
        frontier = frontier
            .iter()
            .flat_map(|cell| cell.neighbours())
            .filter(|cell| map.terrain(*cell) == Some(Terrain::Clear) && !taken.contains(cell) && seen.insert(*cell))
            .collect();
    }
    panic!("no route over clear water from {from:?}");
}

/// Sails `ship` next to `target`, which holds: in sight and within any bombard range.
///
/// Meant for a target on its corner, whose neighbours are clear water (**Main 2.3**); elsewhere the
/// ship may end on a rock.
///
/// # Panics
///
/// Panics if either ship is sunk, or as [`sail`] does.
pub fn approach<C: Chart>(chart: &mut C, ship: ShipId, target: ShipId) {
    let there = position(chart, target);
    sail(chart, ship, |cell| cell.distance(there) == 1);
}

/// Plays rounds where every ship holds until the wind leaves open the course from `ship` to its
/// neighbour `to`.
///
/// # Panics
///
/// Panics if the wind shuts that course for sixty rounds, which **Main 2.4** forbids, if `ship` is
/// sunk, or if `Hold` is rejected.
pub fn wait_for_wind<C: Chart>(chart: &mut C, ship: ShipId, to: Cell) {
    let from = position(chart, ship);
    for _ in 0..60 {
        if !is_upwind(chart, from, to) {
            return;
        }
        hold_round(chart);
    }
    panic!("the wind shut the course from {from:?} to {to:?} for sixty rounds");
}

/// Moors `ship` at `island`, holding for as long as the Island turns it away, and returns the
/// reports of the round in which it moored.
///
/// # Panics
///
/// Panics if the Island turns the ship away for half of the round cap: it may do so for a while,
/// but not forever (**Main 4.1**).
pub fn moor<C: Chart>(chart: &mut C, ship: ShipId, island: IslandId) -> Vec<Report> {
    let action = Action::Moor { island };
    for _ in 0..chart.params().round_cap / 2 {
        if chart.validate(ship, &action).is_ok() {
            return play_round(chart, &[(ship, action)]);
        }
        hold_round(chart);
    }
    panic!("{island:?} turned {ship:?} away for half of the game");
}

/// Whether `ship` is moored, as its own view tells it.
///
/// # Panics
///
/// Panics if `ship` has no view or is sunk.
#[must_use]
pub fn is_moored<C: Chart>(chart: &C, ship: ShipId) -> bool {
    match chart.view_for(ship).expect("ship afloat").ship_status {
        ShipStatus::Afloat { moored, .. } => moored,
        ShipStatus::Sunk { .. } => panic!("ship must be afloat"),
    }
}

/// Every clear water cell of the sea.
#[must_use]
pub fn clear_water<C: Chart>(chart: &C) -> BTreeSet<Cell> {
    chart.map().clear_cells().collect()
}

/// Sails `ship` to the nearest clear cell next to `island`.
///
/// # Panics
///
/// Panics as [`sail`] does.
pub fn sail_to_island<C: Chart>(chart: &mut C, ship: ShipId, island: IslandId) -> Cell {
    let berths: BTreeSet<Cell> = clear_water(chart)
        .into_iter()
        .filter(|cell| {
            let around = cell.neighbours().map(|next| chart.map().terrain(next));
            around.contains(&Some(Terrain::Island(island)))
        })
        .collect();
    sail(chart, ship, |cell| berths.contains(&cell))
}

/// **Main 2.3** step 7: the cells that may hold the Treasure, which are clear water, not adjacent to
/// land, and neither a corner nor adjacent to one.
#[must_use]
pub fn treasure_candidates<C: Chart>(chart: &C) -> BTreeSet<Cell> {
    let map = chart.map();
    let corners = map.corners();
    map.clear_cells()
        .filter(|cell| cell.neighbours().into_iter().all(|next| !map.is_land(next)))
        .filter(|cell| corners.iter().all(|corner| corner.distance(*cell) > 1))
        .collect()
}

/// An Island with land next to `cell`, if there is one.
#[must_use]
pub fn adjacent_island<C: Chart>(chart: &C, cell: Cell) -> Option<IslandId> {
    cell.neighbours()
        .into_iter()
        .find_map(|next| match chart.map().terrain(next) {
            Some(Terrain::Island(island)) => Some(island),
            _ => None,
        })
}

/// A sea of `params` with at least one rock that can be entered from clear water, and all such rocks.
///
/// **Main 2.3** lets a rock lie anywhere away from the corners, even walled in by land, so a sea
/// without such a rock is legal and is drawn again.
///
/// # Panics
///
/// Panics if a hundred seas in a row have none, or if generation keeps failing.
pub fn sea_with_open_rock<C: Chart>(params: &Params) -> (C, BTreeSet<Cell>) {
    for _ in 0..100 {
        let (_, chart) = generate_with::<C>(params);
        let clear = clear_water(&chart);
        let rocks: BTreeSet<Cell> = chart
            .map()
            .water_cells()
            .filter(|cell| !clear.contains(cell) && cell.neighbours().iter().any(|next| clear.contains(next)))
            .collect();
        if !rocks.is_empty() {
            return (chart, rocks);
        }
    }
    panic!("no rock could be entered from clear water in 100 seas");
}

/// Real position of `ship`.
///
/// # Panics
///
/// Panics if `ship` is sunk.
#[must_use]
pub fn position<C: Chart>(chart: &C, ship: ShipId) -> Cell {
    actual_positions(chart)[&ship].unwrap_or_else(|| panic!("{ship:?} must be afloat"))
}

/// Hull left to `ship`, `0` once sunk.
///
/// # Panics
///
/// Panics if an afloat `ship` has no view.
#[must_use]
pub fn hull<C: Chart>(chart: &C, ship: ShipId) -> u32 {
    if chart.is_sunken(ship) {
        return 0;
    }
    match chart.view_for(ship).expect("afloat ship must have a view").ship_status {
        ShipStatus::Afloat { hull, .. } => hull,
        ShipStatus::Sunk { .. } => 0,
    }
}

/// Current ally of `ship`, as its own view tells it.
///
/// # Panics
///
/// Panics if `ship` has no view or is sunk.
#[must_use]
pub fn ally<C: Chart>(chart: &C, ship: ShipId) -> Option<ShipId> {
    match chart.view_for(ship).expect("ship afloat").ship_status {
        ShipStatus::Afloat { ally, .. } => ally,
        ShipStatus::Sunk { .. } => panic!("ship must be afloat"),
    }
}

/// A clue that holds for every cell of a sea of radius `radius`.
///
/// It rules out nothing, so a Chart building tight Clues (**Main 4.1**) never issues it: it is
/// always a clue no ship was issued.
#[must_use]
pub fn universal_true_clue(radius: u32) -> Clue {
    Clue::Within {
        centre: Cell { q: 0, r: 0 },
        radius: radius.saturating_add(1),
    }
}

/// Clues currently held by `ship`.
///
/// # Panics
///
/// Panics if `ship` has no view or is sunk.
#[must_use]
pub fn owned_clues<C: Chart>(chart: &C, ship: ShipId) -> BTreeSet<Clue> {
    match chart.view_for(ship).expect("ship afloat").ship_status {
        ShipStatus::Afloat { owned_clues, .. } => owned_clues,
        ShipStatus::Sunk { .. } => panic!("ship must be afloat"),
    }
}

/// Everything a [`Chart`] exposes through its API, captured at one moment.
///
/// Used to prove that two charts generated from the same seed are observably identical
/// (determinism). The comparison names the first field that differs.
pub struct Observed {
    round: Round,
    weather_seed: Seed,
    outcome: Option<Outcome>,
    params: Params,
    radius: u32,
    corners: [Cell; 6],
    terrain: Vec<(Cell, Option<Terrain>)>,
    water_cells: Vec<Cell>,
    clear_cells: Vec<Cell>,
    spectator: SpectatorView,
    views: Vec<Option<ShipView>>,
    sunken: [bool; 6],
}

impl Observed {
    /// Captures the current observable state of `chart`, map included.
    #[must_use]
    pub fn capture<C: Chart>(chart: &C) -> Self {
        let map = chart.map();
        Self {
            round: chart.round(),
            weather_seed: chart.weather_seed(),
            outcome: chart.outcome(),
            params: chart.params(),
            radius: map.radius(),
            corners: map.corners(),
            terrain: Cell::disc(Cell { q: 0, r: 0 }, map.radius())
                .map(|cell| (cell, map.terrain(cell)))
                .collect(),
            water_cells: map.water_cells().collect(),
            clear_cells: map.clear_cells().collect(),
            spectator: chart.spectator_view(),
            views: ALL_SHIPS.iter().map(|&id| chart.view_for(id)).collect(),
            sunken: ALL_SHIPS.map(|id| chart.is_sunken(id)),
        }
    }

    /// Asserts that `self` and `other` are identical, field by field.
    ///
    /// # Panics
    ///
    /// Panics on the first field that differs, naming it and prefixing `context`.
    pub fn assert_same(&self, other: &Self, context: &str) {
        assert_eq!(self.round, other.round, "{context}: round differs");
        assert_eq!(self.weather_seed, other.weather_seed, "{context}: weather_seed differs");
        assert_eq!(self.outcome, other.outcome, "{context}: outcome differs");
        assert_eq!(self.params, other.params, "{context}: params differ");
        assert_eq!(self.radius, other.radius, "{context}: map radius differs");
        assert_eq!(self.corners, other.corners, "{context}: map corners differ");
        assert!(self.terrain == other.terrain, "{context}: map terrain differs");
        assert!(
            self.water_cells == other.water_cells,
            "{context}: map water_cells order differs"
        );
        assert!(
            self.clear_cells == other.clear_cells,
            "{context}: map clear_cells order differs"
        );
        assert_eq!(self.spectator, other.spectator, "{context}: spectator_view differs");
        for (idx, id) in ALL_SHIPS.iter().enumerate() {
            assert_eq!(
                self.sunken[idx], other.sunken[idx],
                "{context}: is_sunken differs for {id:?}"
            );
            assert_eq!(
                self.views[idx], other.views[idx],
                "{context}: view_for differs for {id:?}"
            );
        }
    }
}

/// Verifies that every ship's [`ShipView`] matches `spectator_view`, which also embeds it
/// (**Protocol 10.1**), and leaks no out-of-sight rival positions.
///
/// # Panics
///
/// Panics if a ship sees a rival outside `visible()` (for itself and any ally), fails
/// to see a visible rival, or has inconsistent self state, if a sunk ship sees anybody, or if the
/// spectator view embeds another view than the one `view_for` returns.
pub fn assert_views_consistent<C: Chart>(chart: &C) {
    let positions = actual_positions(chart);
    let spectator = chart.spectator_view();

    for &viewer in &ALL_SHIPS {
        assert_eq!(
            spectator.ship_views.get(viewer),
            &chart.view_for(viewer),
            "the spectator's view of {viewer:?} differs from its own"
        );
        if chart.is_sunken(viewer) {
            assert_sunk_view(chart, viewer);
        } else {
            assert_afloat_view(chart, viewer, &positions);
        }
    }
}

/// Collects every ship's real position from the spectator view.
#[must_use]
pub fn actual_positions<C: Chart>(chart: &C) -> Positions {
    let sv = chart.spectator_view();
    ALL_SHIPS.iter().map(|&id| (id, *sv.ship_position.get(id))).collect()
}

/// Panics if a sunken ship is still reported as afloat, or sees anybody: it receives nothing
/// (**Main 5.6**).
fn assert_sunk_view<C: Chart>(chart: &C, viewer: ShipId) {
    if let Some(view) = chart.view_for(viewer) {
        assert!(
            matches!(view.ship_status, ShipStatus::Sunk { .. }),
            "sunk ship {viewer:?} has Afloat view_for"
        );
        for target in ALL_SHIPS {
            assert_eq!(
                *view.ship_position.get(target),
                None,
                "sunk {viewer:?} must not see {target:?}"
            );
        }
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
