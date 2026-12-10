use super::helpers::{Observed, generate_reported, generate_with};
use crate::{Chart, GenErrItem, GenError};
use rand::RngExt;
use shared::Params;

/// A [`Params`] value and whether generation must fail with the [`GenError`] under test.
type Case = (Params, bool);

/// Checks every step of [`Chart::generate`]: each [`GenError`], the happy path, and determinism.
///
/// # Panics
///
/// Panics if a wrong [`GenError`] is returned or not implemented, if default generation never
/// succeeds, or if the same seed generates different charts.
pub fn generate<C: Chart>() {
    fails_with_vision_range_too_high::<C>();
    fails_to_place_islands::<C>();
    fails_to_place_cliffs::<C>();
    fails_to_place_rocks::<C>();
    never_fails_with_disconnected_water::<C>();
    fails_to_place_treasure::<C>();
    fails_when_unsolvable::<C>();
    succeeds_with_default_params::<C>();
    is_deterministic::<C>();
}

/// Params for a sea of the given radius, with the largest legal vision range.
fn sea(radius: u32) -> Params {
    Params::default()
        .with_archipelago_radius(radius)
        .with_vision_range(radius - 1)
}

/// Panics unless generation fails with `error` exactly for the cases flagged as failing,
/// and never with `error` for the others.
fn check_step<C: Chart>(cases: &[Case], error: GenError) {
    for (params, fails) in cases {
        let got = generate_reported::<C>(rand::rng().random(), params).err();
        if *fails {
            assert_eq!(got, Some(error), "expected {error:?} for {params:?}");
        } else {
            assert_ne!(got, Some(error), "unexpected {error:?} for {params:?}");
        }
    }
}

/// Panics unless step 2 reports [`GenError::VisionRangeTooHigh`] exactly when `vision >= radius`.
fn fails_with_vision_range_too_high<C: Chart>() {
    let cases = [(0, 1, true), (1, 1, true), (2, 1, false)].map(|(radius, vision, fails)| {
        (
            Params::default()
                .with_archipelago_radius(radius)
                .with_vision_range(vision),
            fails,
        )
    });
    check_step::<C>(&cases, GenError::VisionRangeTooHigh);
}

/// Panics unless step 3 reports [`GenError::CantPlace`] for islands exactly when the sea is too small.
fn fails_to_place_islands<C: Chart>() {
    let cases = [(1, 1, true), (2, 1, false), (2, 2, true)]
        .map(|(radius, islands, fails)| (sea(radius).with_island_count(islands), fails));
    check_step::<C>(
        &cases,
        GenError::CantPlace {
            item: GenErrItem::Island,
        },
    );
}

/// Panics unless step 4 reports [`GenError::CantPlace`] for cliffs exactly when the sea is too small.
fn fails_to_place_cliffs<C: Chart>() {
    let cases = [(1, 0, 1, true), (2, 0, 1, false), (2, 0, 2, true), (2, 1, 1, true)].map(
        |(radius, islands, cliffs, fails)| (sea(radius).with_island_count(islands).with_cliff_count(cliffs), fails),
    );
    check_step::<C>(
        &cases,
        GenError::CantPlace {
            item: GenErrItem::Cliff,
        },
    );
}

/// Panics unless step 5 reports [`GenError::CantPlace`] for rocks exactly when the sea is too small.
fn fails_to_place_rocks<C: Chart>() {
    let cases = [
        (1, 0, 0, 1, true),
        (2, 0, 0, 1, false),
        (2, 0, 1, 1, true),
        (2, 1, 0, 7, true),
    ]
    .map(|(radius, islands, cliffs, rocks, fails)| {
        (
            sea(radius)
                .with_island_count(islands)
                .with_cliff_count(cliffs)
                .with_rock_count(rocks),
            fails,
        )
    });
    check_step::<C>(&cases, GenError::CantPlace { item: GenErrItem::Rock });
}

/// Panics if step 6 ever reports [`GenError::WaterNotConnected`] for the default [`Params`].
fn never_fails_with_disconnected_water<C: Chart>() {
    let cases = [(Params::default(), false); 100];
    check_step::<C>(&cases, GenError::WaterNotConnected);
}

/// Panics unless step 7 reports [`GenError::CantPlace`] for the treasure exactly when the sea is too small.
fn fails_to_place_treasure<C: Chart>() {
    let cases = [(1, true), (2, false)].map(|(radius, fails)| {
        (
            sea(radius).with_island_count(0).with_cliff_count(0).with_rock_count(0),
            fails,
        )
    });
    check_step::<C>(
        &cases,
        GenError::CantPlace {
            item: GenErrItem::Treasure,
        },
    );
}

/// Panics unless step 9 reports [`GenError::Unsolvable`] on a sea with too few clues.
fn fails_when_unsolvable<C: Chart>() {
    let params = Params::default()
        .with_archipelago_radius(10)
        .with_vision_range(1)
        .with_island_count(0)
        .with_cliff_count(0)
        .with_rock_count(0);
    check_step::<C>(&[(params, true)], GenError::Unsolvable);
}

/// Panics if the default [`Params`] never generate a [`Chart`], even after many seeds.
fn succeeds_with_default_params<C: Chart>() {
    generate_with::<C>(&Params::default());
}

/// Panics if generating twice with the same `(seed, params)` gives observably different charts.
fn is_deterministic<C: Chart>() {
    let params = Params::default();
    let (seed, first) = generate_with::<C>(&params);
    let second = generate_reported::<C>(seed, &params).expect("same seed must succeed deterministically");
    Observed::capture(&first).assert_same(&Observed::capture(&second), "same seed");
}
