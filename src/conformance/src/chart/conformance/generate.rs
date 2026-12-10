use super::{ALL_SHIPS, assert_map_invariants, generate_with};
use crate::{Chart, GenErrItem, GenError};
use geometry::Map;
use rand::RngExt;
use shared::Params;

/// Should implement all the [`Chart::generate()`] functions
///
/// # Panics
///
/// Panics if it doesn't implement some errors or a generation is not working
pub fn generate<C: Chart>() {
    generr_vision::<C>();
    generr_placing_island::<C>();
    generr_placing_cliffs::<C>();
    generr_placing_rocks::<C>();
    generr_water_connected::<C>();
    generr_placing_treasure::<C>();
    generr_solvable::<C>();

    generate_ok::<C>();
}

/// Checks if step 2 of [`Chart::generate`] fails or succeeds correctly
///
/// # Panics
///
/// Panics if the wrong [`GenError`] is returned or not implemented
pub fn generr_vision<C: Chart>() {
    struct TestCase {
        a_radius: u32,
        v_radius: u32,
        errors: bool,
    }

    let cases = [
        TestCase {
            a_radius: 0,
            v_radius: 1,
            errors: true,
        },
        TestCase {
            a_radius: 1,
            v_radius: 1,
            errors: true,
        },
        TestCase {
            a_radius: 2,
            v_radius: 1,
            errors: false,
        },
    ];

    for case in cases {
        let mut rng = rand::rng();

        let seed: u64 = rng.random();
        let params = Params::default()
            .with_archipelago_radius(case.a_radius)
            .with_vision_range(case.v_radius);

        let gen_chart = C::generate(seed, &params);

        if case.errors {
            assert!(gen_chart.is_err());
            assert_eq!(gen_chart.err().unwrap(), GenError::VisionRangeTooHigh);
        } else if gen_chart.is_err() {
            assert_ne!(gen_chart.err().unwrap(), GenError::VisionRangeTooHigh);
        } else {
            assert!(gen_chart.is_ok());
        }
    }
}

/// Checks if step 3 of [`Chart::generate`] fails or succeeds correctly
///
/// # Panics
///
/// Panics if the wrong [`GenError`] is returned or not implemented
pub fn generr_placing_island<C: Chart>() {
    #[derive(Debug)]
    struct TestCase {
        a_radius: u32,
        n_islands: u8,
        errors: bool,
    }

    let cases = [
        TestCase {
            a_radius: 1,
            n_islands: 1,
            errors: true,
        },
        TestCase {
            a_radius: 2,
            n_islands: 1,
            errors: false,
        },
        TestCase {
            a_radius: 2,
            n_islands: 2,
            errors: true,
        },
    ];

    for case in cases {
        dbg!(&case);

        let mut rng = rand::rng();

        let seed: u64 = rng.random();
        let params = Params::default()
            .with_archipelago_radius(case.a_radius)
            .with_vision_range(case.a_radius - 1)
            .with_island_count(case.n_islands);

        let gen_chart = C::generate(seed, &params);

        if case.errors {
            assert!(gen_chart.is_err());
            assert_eq!(
                gen_chart.err().unwrap(),
                GenError::CantPlace {
                    item: GenErrItem::Island
                }
            );
        } else if gen_chart.is_err() {
            assert_ne!(
                gen_chart.err().unwrap(),
                GenError::CantPlace {
                    item: GenErrItem::Island
                }
            );
        } else {
            assert!(gen_chart.is_ok());
        }
    }
}

/// Checks if step 4 of [`Chart::generate`] fails or succeeds correctly
///
/// # Panics
///
/// Panics if the wrong [`GenError`] is returned or not implemented
pub fn generr_placing_cliffs<C: Chart>() {
    #[derive(Debug)]
    struct TestCase {
        a_radius: u32,
        n_islands: u8,
        n_cliffs: u16,
        errors: bool,
    }

    let cases = [
        TestCase {
            a_radius: 1,
            n_islands: 0,
            n_cliffs: 1,
            errors: true,
        },
        TestCase {
            a_radius: 2,
            n_islands: 0,
            n_cliffs: 1,
            errors: false,
        },
        TestCase {
            a_radius: 2,
            n_islands: 0,
            n_cliffs: 2,
            errors: true,
        },
        TestCase {
            a_radius: 2,
            n_islands: 1,
            n_cliffs: 1,
            errors: true,
        },
    ];

    for case in cases {
        dbg!(&case);

        let mut rng = rand::rng();

        let seed: u64 = rng.random();
        let params = Params::default()
            .with_archipelago_radius(case.a_radius)
            .with_vision_range(case.a_radius - 1)
            .with_island_count(case.n_islands)
            .with_cliff_count(case.n_cliffs);

        let gen_chart = C::generate(seed, &params);

        if case.errors {
            assert!(gen_chart.is_err());
            assert_eq!(
                gen_chart.err().unwrap(),
                GenError::CantPlace {
                    item: GenErrItem::Cliff
                }
            );
        } else if gen_chart.is_err() {
            assert_ne!(
                gen_chart.err().unwrap(),
                GenError::CantPlace {
                    item: GenErrItem::Cliff
                }
            );
        } else {
            assert!(gen_chart.is_ok());
        }
    }
}

/// Checks if step 5 of [`Chart::generate`] fails or succeeds correctly
///
/// # Panics
///
/// Panics if the wrong [`GenError`] is returned or not implemented
pub fn generr_placing_rocks<C: Chart>() {
    #[derive(Debug)]
    struct TestCase {
        a_radius: u32,
        n_islands: u8,
        n_cliffs: u16,
        n_rocks: u16,
        errors: bool,
    }

    let cases = [
        TestCase {
            a_radius: 1,
            n_islands: 0,
            n_cliffs: 0,
            n_rocks: 1,
            errors: true,
        },
        TestCase {
            a_radius: 2,
            n_islands: 0,
            n_cliffs: 0,
            n_rocks: 1,
            errors: false,
        },
        TestCase {
            a_radius: 2,
            n_islands: 0,
            n_cliffs: 1,
            n_rocks: 1,
            errors: true,
        },
        TestCase {
            a_radius: 2,
            n_islands: 1,
            n_cliffs: 0,
            n_rocks: 7,
            errors: true,
        },
    ];

    for case in cases {
        dbg!(&case);

        let mut rng = rand::rng();

        let seed: u64 = rng.random();
        let params = Params::default()
            .with_archipelago_radius(case.a_radius)
            .with_vision_range(case.a_radius - 1)
            .with_island_count(case.n_islands)
            .with_cliff_count(case.n_cliffs)
            .with_rock_count(case.n_rocks);

        let gen_chart = C::generate(seed, &params);

        if case.errors {
            assert!(gen_chart.is_err());
            assert_eq!(gen_chart.err().unwrap(), GenError::CantPlace { item: GenErrItem::Rock });
        } else if gen_chart.is_err() {
            assert_ne!(gen_chart.err().unwrap(), GenError::CantPlace { item: GenErrItem::Rock });
        } else {
            assert!(gen_chart.is_ok());
        }
    }
}

/// Checks if water is connected (step 6)
///
/// # Panics
///
/// Ideally [`GenError::WaterNotConnected`] should never be true
pub fn generr_water_connected<C: Chart>() {
    let mut rng = rand::rng();

    for _ in 0..100 {
        let seed: u64 = rng.random();
        let params = Params::default();

        let gen_chart = C::generate(seed, &params);

        if gen_chart.is_err() {
            assert_ne!(gen_chart.err().unwrap(), GenError::WaterNotConnected);
        } else {
            assert!(gen_chart.is_ok());
        }
    }
}

/// Checks if step 5 of [`Chart::generate`] fails or succeeds correctly
///
/// # Panics
///
/// Panics if the wrong [`GenError`] is returned or not implemented
pub fn generr_placing_treasure<C: Chart>() {
    #[derive(Debug)]
    struct TestCase {
        a_radius: u32,
        n_islands: u8,
        n_cliffs: u16,
        n_rocks: u16,
        errors: bool,
    }

    let cases = [
        TestCase {
            a_radius: 1,
            n_islands: 0,
            n_cliffs: 0,
            n_rocks: 0,
            errors: true,
        },
        TestCase {
            a_radius: 2,
            n_islands: 0,
            n_cliffs: 0,
            n_rocks: 0,
            errors: false,
        },
    ];

    for case in cases {
        dbg!(&case);

        let mut rng = rand::rng();

        let seed: u64 = rng.random();
        let params = Params::default()
            .with_archipelago_radius(case.a_radius)
            .with_vision_range(case.a_radius - 1)
            .with_island_count(case.n_islands)
            .with_cliff_count(case.n_cliffs)
            .with_rock_count(case.n_rocks);

        let gen_chart = C::generate(seed, &params);

        if case.errors {
            assert!(gen_chart.is_err());
            assert_eq!(
                gen_chart.err().unwrap(),
                GenError::CantPlace {
                    item: GenErrItem::Treasure
                }
            );
        } else if gen_chart.is_err() {
            assert_ne!(
                gen_chart.err().unwrap(),
                GenError::CantPlace {
                    item: GenErrItem::Treasure
                }
            );
        } else {
            assert!(gen_chart.is_ok());
        }
    }
}

/// Checks if step 9 of [`Chart::generate`] fails or succeeds correctly
///
/// # Panics
///
/// Panics if the wrong [`GenError`] is returned or not implemented
pub fn generr_solvable<C: Chart>() {
    let mut rng = rand::rng();

    let seed: u64 = rng.random();
    let params = Params::default()
        .with_archipelago_radius(10)
        .with_vision_range(1)
        .with_island_count(0)
        .with_cliff_count(0)
        .with_rock_count(0);

    let gen_chart = C::generate(seed, &params);

    assert!(gen_chart.is_err());
    assert_eq!(gen_chart.err().unwrap(), GenError::Unsolvable);
}

/// Check wether a [`Chart::generates`] generates a [`Chart`] with default [`Params`]
/// and doesn't just produce errors
///
/// # Panics
///
/// Panics if after `10_000` retires generation still fails
pub fn generate_ok<C: Chart>() {
    let mut rng = rand::rng();

    let mut seed: u64 = rng.random();
    let params = Params::default();

    let mut max_retires: u16 = 10_000;
    let mut gen_chart = C::generate(seed, &params);

    while gen_chart.is_err() && max_retires > 0 {
        gen_chart = C::generate(seed, &params);

        seed = seed.saturating_add(1);
        max_retires = max_retires.saturating_sub(1);

        if seed == u64::MAX {
            seed = rng.random();
        }
    }

    assert!(gen_chart.is_ok());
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
