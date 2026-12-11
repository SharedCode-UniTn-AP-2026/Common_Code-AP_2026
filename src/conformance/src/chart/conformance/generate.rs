use super::helpers::{Observed, generate_reported, generate_with};
use crate::{Chart, GenErrItem, GenError};
use rand::RngExt;
use shared::Params;

/// Checks [`Chart::generate`] against **Main 2.3** and **Main 10.1**.
///
/// Passing guarantees that each [`GenError`] is returned for parameters that make its step
/// impossible, that an open sea never fails the connectivity check, that the default [`Params`]
/// generate a chart, and that the same seed generates observably identical charts in one process.
///
/// # Panics
///
/// Panics if a step returns the wrong [`GenError`] (or none) for impossible parameters, if an open
/// sea is reported as disconnected, if 100 random seeds all fail with the default [`Params`], or if
/// two charts generated from the same seed differ.
pub fn generate<C: Chart>() {
    fails_with_vision_range_too_high::<C>();
    fails_to_place_islands::<C>();
    fails_to_place_cliffs::<C>();
    fails_to_place_rocks::<C>();
    open_sea_is_connected::<C>();
    fails_to_place_treasure::<C>();
    fails_when_unsolvable::<C>();
    is_deterministic::<C>();
}

/// Params for a sea of the given radius, with the largest legal vision range.
fn sea(radius: u32) -> Params {
    Params::default()
        .with_archipelago_radius(radius)
        .with_vision_range(radius.saturating_sub(1))
}

/// Generates once with a random seed and returns the error, if any.
fn error_for<C: Chart>(params: &Params) -> Option<GenError> {
    generate_reported::<C>(rand::rng().random(), params).err()
}

/// Panics unless generation fails with exactly `error` for every one of `cases`.
///
/// Every case must make its step impossible, so the error does not depend on the seed.
fn check_step<C: Chart>(cases: &[Params], error: GenError) {
    for params in cases {
        assert_eq!(error_for::<C>(params), Some(error), "expected {error:?} for {params:?}");
    }
}

/// **Main 2.3** step 2: refuse the parameters when the radius does not exceed the vision range.
///
/// Panics unless `vision > radius` gives [`GenError::VisionRangeTooHigh`], or if `vision <= radius`
/// gives it. Step 2 is a pure parameter check, so both directions hold for every seed.
fn fails_with_vision_range_too_high<C: Chart>() {
    let refused = [(0, 1), (1, 1)].map(|(radius, vision)| {
        Params::default()
            .with_archipelago_radius(radius)
            .with_vision_range(vision)
    });
    check_step::<C>(&refused, GenError::VisionRangeTooHigh);

    let accepted = Params::default().with_archipelago_radius(2).with_vision_range(1);
    assert_ne!(
        error_for::<C>(&accepted),
        Some(GenError::VisionRangeTooHigh),
        "radius 2 exceeds vision 1 and must not be refused"
    );
}

/// **Main 2.3** step 3: no footprint may include a corner or a cell adjacent to one.
///
/// Panics unless [`GenError::CantPlace`] for islands is returned when no cell, or too few cells,
/// are left: at radius 1 every cell is a corner or touches one; at radius 2 only the centre is free.
fn fails_to_place_islands<C: Chart>() {
    let cases = [(1, 1), (2, 2)].map(|(radius, islands)| sea(radius).with_island_count(islands));
    check_step::<C>(
        &cases,
        GenError::CantPlace {
            item: GenErrItem::Island,
        },
    );
}

/// **Main 2.3** step 4: a cliff may not be a corner, touch one, or touch an Island's footprint.
///
/// Panics unless [`GenError::CantPlace`] for cliffs is returned when no cell, or too few cells, are
/// left: at radius 1 none, at radius 2 only the centre. No islands are requested, so step 3 cannot
/// fail first.
fn fails_to_place_cliffs<C: Chart>() {
    let cases = [(1, 1), (2, 2)].map(|(radius, cliffs)| sea(radius).with_island_count(0).with_cliff_count(cliffs));
    check_step::<C>(
        &cases,
        GenError::CantPlace {
            item: GenErrItem::Cliff,
        },
    );
}

/// **Main 2.3** step 5: a rock may not be a corner nor adjacent to one, and must be on water.
///
/// Panics unless [`GenError::CantPlace`] for rocks is returned when no cell, or too few cells, are
/// left: at radius 1 none, at radius 2 only the centre. No islands or cliffs are requested, so
/// steps 3 and 4 cannot fail first.
fn fails_to_place_rocks<C: Chart>() {
    let cases = [(1, 1), (2, 2)].map(|(radius, rocks)| {
        sea(radius)
            .with_island_count(0)
            .with_cliff_count(0)
            .with_rock_count(rocks)
    });
    check_step::<C>(&cases, GenError::CantPlace { item: GenErrItem::Rock });
}

/// **Main 2.3** step 6: water must be connected by clear water alone.
///
/// With no islands, cliffs or rocks every cell is clear water, and the hexagon is connected, so
/// panics if generation ever returns [`GenError::WaterNotConnected`].
fn open_sea_is_connected<C: Chart>() {
    let open = Params::default()
        .with_island_count(0)
        .with_cliff_count(0)
        .with_rock_count(0);
    assert_ne!(
        error_for::<C>(&open),
        Some(GenError::WaterNotConnected),
        "a sea with no land and no rocks is connected"
    );
}

/// **Main 2.3** step 7: the Treasure is not a corner nor adjacent to one, nor adjacent to land.
///
/// Panics unless [`GenError::CantPlace`] for the treasure is returned when no cell qualifies: at
/// radius 1 every cell is a corner or touches one.
fn fails_to_place_treasure<C: Chart>() {
    let empty = sea(2).with_island_count(0).with_cliff_count(1).with_rock_count(0);
    check_step::<C>(
        &[empty],
        GenError::CantPlace {
            item: GenErrItem::Treasure,
        },
    );
}

/// **Main 2.3** step 9 and **Main 4.3** sufficiency: the Clues must narrow the sea to a single cell.
///
/// With no islands there are no Clues, and a radius-10 sea leaves many candidate cells, so panics
/// unless generation returns [`GenError::Unsolvable`].
fn fails_when_unsolvable<C: Chart>() {
    let params = Params::default()
        .with_archipelago_radius(10)
        .with_vision_range(1)
        .with_island_count(0)
        .with_cliff_count(0)
        .with_rock_count(0);
    check_step::<C>(&[params], GenError::Unsolvable);
}

/// **Main 10.1**: the same seed must give the same world.
///
/// Generates with the default [`Params`] (which also shows they can succeed) and again with the
/// accepted seed, then panics if any observable field differs, map included. Only the in-process
/// half of **Main 10.1** is checked; comparing across two processes is out of scope.
fn is_deterministic<C: Chart>() {
    let params = Params::default();
    let (seed, first) = generate_with::<C>(&params);
    let second = generate_reported::<C>(seed, &params).expect("same seed must succeed deterministically");
    Observed::capture(&first).assert_same(&Observed::capture(&second), "same seed");
}
