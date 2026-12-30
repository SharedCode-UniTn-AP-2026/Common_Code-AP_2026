#![allow(clippy::pedantic)] // no need for pedantic clippy here

use std::collections::HashSet;

use super::*; // brings everything from clues to tests
use geometry::{DefaultMap, Map, Terrain};

// -----------------------------------------------------------------------------
// Helpers
// -----------------------------------------------------------------------------

// a small helper to create cells inline
fn cell(q: i32, r: i32) -> Cell {
    Cell { q, r }
}

// helper for map generation of arbitrary size and with all clear terrain
pub fn create_empty_map(radius: u32) -> DefaultMap {
    let cells = Cell { q: 0, r: 0 }
        .disc(radius)
        .map(|cell| (cell, Terrain::Clear));

    DefaultMap::try_new(radius, cells).expect("valid radius for clear_map")
}

fn true_cells(map: &impl Map, clue: Clue) -> HashSet<Cell> {
    Cell { q: 0, r: 0 }
        .disc(map.radius())
        .filter(|&c| map.contains(c) && clue.holds(c))
        .collect()
}

// -----------------------------------------------------------------------------
// Common tests
// -----------------------------------------------------------------------------

mod common_tests {
    use super::*;

    #[test]
    fn display_variants() {
        let c1 = cell(1, -2);
        let c2 = cell(17, 91);

        let cases = [
            (
                Clue::Within {
                    centre: c1,
                    radius: 3,
                },
                "The treasure is within 3 units of (1,-2,1) cell",
            ),
            (
                Clue::Beyond {
                    centre: c1,
                    radius: 3,
                },
                "The treasure is beyond 3 units from the (1,-2,1) cell",
            ),
            (
                Clue::HalfPlane {
                    axis: Axis::Q,
                    bound: Bound::AtLeast(4),
                },
                "The treasure is at least 4 on the Q axis",
            ),
            (
                Clue::HalfPlane {
                    axis: Axis::S,
                    bound: Bound::AtMost(-2),
                },
                "The treasure is at most -2 on the S axis",
            ),
            (
                Clue::Nearer { a: c1, b: c2 },
                "The treasure is nearer to (1, -2, 1) than to (17, 91, -108)",
            ),
        ];

        for (clue, expected) in cases {
            assert_eq!(clue.to_string(), expected);
        }
    }

    #[test]
    fn weakened_clue_accepts_everything_the_original_accepted() {
        let map = create_empty_map(90);

        let clues = [
            Clue::Within {
                centre: cell(-32, -24),
                radius: 3,
            },
            Clue::Beyond {
                centre: cell(42, -43),
                radius: 4,
            },
            Clue::HalfPlane {
                axis: Axis::S,
                bound: Bound::AtLeast(-15),
            },
            Clue::HalfPlane {
                axis: Axis::Q,
                bound: Bound::AtMost(20),
            },
            Clue::Nearer {
                a: cell(-13, 15),
                b: cell(-8, 10),
            },
        ];

        for clue in clues {
            let original = true_cells(&map, clue);

            for times in [0, 1, 2, 3, 5] {
                let weaker = match clue.weaken(map.radius(), times) {
                    Ok(weaker) => weaker,

                    Err(DefaultClueError::TimesTooLow) => {
                        assert!(matches!(clue, Clue::Nearer { .. }));
                        assert!(times < 2);
                        continue;
                    }

                    Err(error) => {
                        panic!("{clue:?}, times {times}: unexpected error {error:?}");
                    }
                };

                let weaker_cells = true_cells(&map, weaker);
                let lost: Vec<_> = original.difference(&weaker_cells).collect();

                assert!(
                    lost.is_empty(),
                    "{clue:?} -> {weaker:?}, times {times}, lost cells {lost:?}"
                );
            }
        }
    }

    #[test]
    fn weaken_and_is_weaker_than_agree() {
        let map = create_empty_map(30);

        let clues = [
            Clue::Within {
                centre: cell(1, -2),
                radius: 3,
            },
            Clue::Beyond {
                centre: cell(0, 0),
                radius: 10,
            },
            Clue::HalfPlane {
                axis: Axis::S,
                bound: Bound::AtLeast(-2),
            },
            Clue::HalfPlane {
                axis: Axis::Q,
                bound: Bound::AtMost(3),
            },
            Clue::Nearer {
                a: cell(0, 0),
                b: cell(2, 1),
            },
            Clue::Nearer {
                a: cell(3, -4),
                b: cell(4, -3),
            },
            Clue::Nearer {
                a: cell(0, 0),
                b: cell(-3, 2),
            },
        ];

        for clue in clues {
            for times in [2, 3, 5] {
                let weaker = clue
                    .weaken(map.radius(), times)
                    .unwrap_or_else(|e| panic!("{clue:?}, times {times}: {e:?}"));

                assert_eq!(weaker.is_weaker_than(clue), Ok(true));
                assert_eq!(clue.is_weaker_than(weaker), Ok(false));
            }
        }
    }
}

// -----------------------------------------------------------------------------
// Holds tests
// -----------------------------------------------------------------------------

mod holds_tests {
    use super::*;

    #[test]
    fn within_holds_up_to_radius() {
        let clue = Clue::Within {
            centre: cell(0, 0),
            radius: 2,
        };

        assert!(clue.holds(cell(0, 0)));
        assert!(clue.holds(cell(2, 0)));
        assert!(!clue.holds(cell(3, 0)));
    }

    #[test]
    fn beyond_holds_strictly_past_radius() {
        let clue = Clue::Beyond {
            centre: cell(0, 0),
            radius: 2,
        };

        assert!(clue.holds(cell(3, 0)));
        assert!(!clue.holds(cell(2, 0)));
        assert!(!clue.holds(cell(0, 0)));
    }

    #[test]
    fn half_plane_bounds_are_inclusive() {
        let c = cell(3, -1);

        let at_least = |k| Clue::HalfPlane {
            axis: Axis::Q,
            bound: Bound::AtLeast(k),
        };

        let at_most = |k| Clue::HalfPlane {
            axis: Axis::Q,
            bound: Bound::AtMost(k),
        };

        assert!(at_least(3).holds(c));
        assert!(!at_least(4).holds(c));
        assert!(at_most(4).holds(c));
        assert!(!at_most(2).holds(c));
    }

    #[test]
    fn half_plane_supports_all_axes() {
        let c = cell(3, -1);

        // q = 3, r = -1, s = -2
        assert!(Clue::HalfPlane {
            axis: Axis::Q,
            bound: Bound::AtLeast(3),
        }
        .holds(c));

        assert!(Clue::HalfPlane {
            axis: Axis::R,
            bound: Bound::AtMost(-1),
        }
        .holds(c));

        assert!(Clue::HalfPlane {
            axis: Axis::S,
            bound: Bound::AtLeast(-2),
        }
        .holds(c));
    }

    #[test]
    fn nearer_holds_when_closer() {
        let clue = Clue::Nearer {
            a: cell(0, 0),
            b: cell(4, 0),
        };

        assert!(clue.holds(cell(1, 0)));
        assert!(clue.holds(cell(-1, -1)));
        assert!(!clue.holds(cell(3, 0)));
    }

    #[test]
    fn nearer_does_not_hold_on_equal_distances() {
        let clue = Clue::Nearer {
            a: cell(0, 0),
            b: cell(4, 0),
        };

        assert!(!clue.holds(cell(2, 0)));
    }

    #[test]
    fn nearer_works_with_non_origin_reference() {
        let clue = Clue::Nearer {
            a: cell(3, -2),
            b: cell(7, -2),
        };

        assert!(clue.holds(cell(4, -2)));
        assert!(!clue.holds(cell(6, -2)));
    }
}

// -----------------------------------------------------------------------------
// is_within_radius tests
// -----------------------------------------------------------------------------

mod is_within_radius_tests {
    use super::*;

    #[test]
    fn origin_is_within_every_nonnegative_radius() {
        assert!(is_within_radius(cell(0, 0), 0));
        assert!(is_within_radius(cell(0, 0), 10));
    }

    #[test]
    fn cells_on_the_boundary_are_within_radius() {
        assert!(is_within_radius(cell(5, 0), 5));
        assert!(is_within_radius(cell(0, -5), 5));
        assert!(is_within_radius(cell(-5, 5), 5));
    }

    #[test]
    fn cells_outside_radius_are_rejected() {
        assert!(!is_within_radius(cell(6, 0), 5));
        assert!(!is_within_radius(cell(0, -6), 5));
        assert!(!is_within_radius(cell(-6, 6), 5));
    }

    #[test]
    fn large_but_valid_coordinates_are_accepted() {
        let c = cell(i32::MAX, -i32::MAX);

        // s = 0, so all three coordinates are representable.
        assert!(is_within_radius(c, u32::MAX));
    }

    #[test]
    fn panics_when_s_coordinate_overflows() {
        let c = cell(i32::MIN, 0);

        let result = std::panic::catch_unwind(|| {
            is_within_radius(c, u32::MAX);
        });

        assert!(result.is_err());
    }

    #[test]
    fn panics_when_distance_exceeds_u32_max() {
        let c = cell(i32::MIN, 1);

        // s = i32::MAX, so s() itself does not overflow.
        // However, the sum of absolute coordinate differences exceeds u32::MAX.
        let result = std::panic::catch_unwind(|| {
            is_within_radius(c, u32::MAX);
        });

        assert!(result.is_err());
    }

    #[test]
    fn short_circuits_before_distance_when_q_exceeds_radius() {
        let c = cell(i32::MIN, 0);

        // q exceeds the radius, so distance() is never called.
        assert!(!is_within_radius(c, i32::MAX as u32));
    }
}

// -----------------------------------------------------------------------------
// is_weaker_than tests
// -----------------------------------------------------------------------------

mod is_weaker_than_tests {
    use super::*;

    // ---- Within ----

    #[test]
    fn within_larger_radius_is_weaker() {
        let c = cell(0, 0);

        let weak = Clue::Within {
            centre: c,
            radius: 5,
        };

        let strong = Clue::Within {
            centre: c,
            radius: 2,
        };

        assert_eq!(weak.is_weaker_than(strong), Ok(true));
        assert_eq!(strong.is_weaker_than(weak), Ok(false));
    }

    #[test]
    fn equal_within_clues_are_not_weaker() {
        let clue = Clue::Within {
            centre: cell(0, 0),
            radius: 5,
        };

        assert_eq!(clue.is_weaker_than(clue), Ok(false));
    }

    #[test]
    fn within_different_centres_return_error() {
        let x = Clue::Within {
            centre: cell(0, 0),
            radius: 3,
        };

        let y = Clue::Within {
            centre: cell(1, 0),
            radius: 3,
        };

        assert_eq!(
            x.is_weaker_than(y),
            Err(DefaultClueError::DifferentReferenceCells)
        );
    }

    // ---- Beyond ----

    #[test]
    fn beyond_smaller_radius_is_weaker() {
        let c = cell(0, 0);

        let weak = Clue::Beyond {
            centre: c,
            radius: 1,
        };

        let strong = Clue::Beyond {
            centre: c,
            radius: 4,
        };

        assert_eq!(weak.is_weaker_than(strong), Ok(true));
        assert_eq!(strong.is_weaker_than(weak), Ok(false));
    }

    #[test]
    fn equal_beyond_clues_are_not_weaker() {
        let clue = Clue::Beyond {
            centre: cell(0, 0),
            radius: 5,
        };

        assert_eq!(clue.is_weaker_than(clue), Ok(false));
    }

    #[test]
    fn beyond_different_centres_return_error() {
        let x = Clue::Beyond {
            centre: cell(0, 0),
            radius: 3,
        };

        let y = Clue::Beyond {
            centre: cell(1, 0),
            radius: 3,
        };

        assert_eq!(
            x.is_weaker_than(y),
            Err(DefaultClueError::DifferentReferenceCells)
        );
    }

    // ---- HalfPlane ----

    #[test]
    fn half_plane_lower_at_least_bound_is_weaker() {
        let weak = Clue::HalfPlane {
            axis: Axis::Q,
            bound: Bound::AtLeast(1),
        };

        let strong = Clue::HalfPlane {
            axis: Axis::Q,
            bound: Bound::AtLeast(5),
        };

        assert_eq!(weak.is_weaker_than(strong), Ok(true));
        assert_eq!(strong.is_weaker_than(weak), Ok(false));
    }

    #[test]
    fn half_plane_higher_at_most_bound_is_weaker() {
        let weak = Clue::HalfPlane {
            axis: Axis::R,
            bound: Bound::AtMost(8),
        };

        let strong = Clue::HalfPlane {
            axis: Axis::R,
            bound: Bound::AtMost(3),
        };

        assert_eq!(weak.is_weaker_than(strong), Ok(true));
        assert_eq!(strong.is_weaker_than(weak), Ok(false));
    }

    #[test]
    fn equal_half_plane_clues_are_not_weaker() {
        let clue = Clue::HalfPlane {
            axis: Axis::S,
            bound: Bound::AtLeast(-2),
        };

        assert_eq!(clue.is_weaker_than(clue), Ok(false));
    }

    #[test]
    fn half_plane_different_axes_return_error() {
        let x = Clue::HalfPlane {
            axis: Axis::Q,
            bound: Bound::AtLeast(1),
        };

        let y = Clue::HalfPlane {
            axis: Axis::R,
            bound: Bound::AtLeast(1),
        };

        assert_eq!(x.is_weaker_than(y), Err(DefaultClueError::DifferentAxes));
    }

    #[test]
    fn half_plane_different_bound_kinds_return_error() {
        let x = Clue::HalfPlane {
            axis: Axis::Q,
            bound: Bound::AtLeast(1),
        };

        let y = Clue::HalfPlane {
            axis: Axis::Q,
            bound: Bound::AtMost(1),
        };

        assert_eq!(
            x.is_weaker_than(y),
            Err(DefaultClueError::DifferentBoundKinds)
        );
    }

    // ---- Nearer ----

    #[test]
    fn nearer_farther_b_on_same_ray_is_weaker() {
        let a = cell(0, 0);

        let weak = Clue::Nearer { a, b: cell(3, 0) };

        let strong = Clue::Nearer { a, b: cell(1, 0) };

        assert_eq!(weak.is_weaker_than(strong), Ok(true));
        assert_eq!(strong.is_weaker_than(weak), Ok(false));
    }

    #[test]
    fn nearer_works_with_non_origin_reference() {
        let a = cell(3, -2);

        let weak = Clue::Nearer { a, b: cell(6, -2) };

        let strong = Clue::Nearer { a, b: cell(4, -2) };

        assert_eq!(weak.is_weaker_than(strong), Ok(true));
        assert_eq!(strong.is_weaker_than(weak), Ok(false));
    }

    #[test]
    fn nearer_works_with_negative_direction() {
        let a = cell(0, 0);

        let weak = Clue::Nearer { a, b: cell(-4, 0) };

        let strong = Clue::Nearer { a, b: cell(-2, 0) };

        assert_eq!(weak.is_weaker_than(strong), Ok(true));
        assert_eq!(strong.is_weaker_than(weak), Ok(false));
    }

    #[test]
    fn nearer_works_with_diagonal_direction() {
        let a = cell(0, 0);

        let weak = Clue::Nearer { a, b: cell(3, -3) };

        let strong = Clue::Nearer { a, b: cell(1, -1) };

        assert_eq!(weak.is_weaker_than(strong), Ok(true));
    }

    #[test]
    fn equal_nearer_clues_are_not_weaker() {
        let clue = Clue::Nearer {
            a: cell(0, 0),
            b: cell(2, 0),
        };

        assert_eq!(clue.is_weaker_than(clue), Ok(false));
    }

    #[test]
    fn nearer_different_reference_cells_return_error() {
        let x = Clue::Nearer {
            a: cell(0, 0),
            b: cell(2, 0),
        };

        let y = Clue::Nearer {
            a: cell(1, 0),
            b: cell(3, 0),
        };

        assert_eq!(
            x.is_weaker_than(y),
            Err(DefaultClueError::DifferentReferenceCells)
        );
    }

    #[test]
    fn nearer_different_directions_return_error() {
        let a = cell(0, 0);

        let x = Clue::Nearer { a, b: cell(3, 0) };

        let y = Clue::Nearer { a, b: cell(0, 3) };

        assert_eq!(
            x.is_weaker_than(y),
            Err(DefaultClueError::DifferentDirections)
        );
    }

    #[test]
    fn nearer_opposite_directions_return_error() {
        let a = cell(0, 0);

        let x = Clue::Nearer { a, b: cell(3, 0) };

        let y = Clue::Nearer { a, b: cell(-3, 0) };

        assert_eq!(
            x.is_weaker_than(y),
            Err(DefaultClueError::DifferentDirections)
        );
    }

    #[test]
    fn nearer_first_clue_with_identical_coordinates_returns_error() {
        let x = Clue::Nearer {
            a: cell(0, 0),
            b: cell(0, 0),
        };

        let y = Clue::Nearer {
            a: cell(0, 0),
            b: cell(2, 0),
        };

        assert_eq!(x.is_weaker_than(y), Err(DefaultClueError::SameCoordinates));
    }

    #[test]
    fn nearer_second_clue_with_identical_coordinates_returns_error() {
        let x = Clue::Nearer {
            a: cell(0, 0),
            b: cell(2, 0),
        };

        let y = Clue::Nearer {
            a: cell(0, 0),
            b: cell(0, 0),
        };

        assert_eq!(x.is_weaker_than(y), Err(DefaultClueError::SameCoordinates));
    }

    // ---- Different kinds ----

    #[test]
    fn different_clue_kinds_return_error() {
        let within = Clue::Within {
            centre: cell(0, 0),
            radius: 3,
        };

        let beyond = Clue::Beyond {
            centre: cell(0, 0),
            radius: 3,
        };

        let half = Clue::HalfPlane {
            axis: Axis::Q,
            bound: Bound::AtLeast(0),
        };

        let nearer = Clue::Nearer {
            a: cell(0, 0),
            b: cell(1, 0),
        };

        let cases = [
            (within, beyond),
            (within, half),
            (within, nearer),
            (beyond, within),
            (beyond, half),
            (beyond, nearer),
            (half, within),
            (half, beyond),
            (half, nearer),
            (nearer, within),
            (nearer, beyond),
            (nearer, half),
        ];

        for (first, second) in cases {
            assert_eq!(
                first.is_weaker_than(second),
                Err(DefaultClueError::DifferentKinds)
            );
        }
    }
}

// -----------------------------------------------------------------------------
// weaken tests
// -----------------------------------------------------------------------------

mod weaken_tests {
    use super::*;

    // ---- Within ----

    #[test]
    fn within_increases_radius() {
        let clue = Clue::Within {
            centre: cell(5, 5),
            radius: 4,
        };

        assert_eq!(
            clue.weaken(100, 2),
            Ok(Clue::Within {
                centre: cell(5, 5),
                radius: 6,
            })
        );
    }

    #[test]
    fn within_times_zero_returns_same_clue() {
        let clue = Clue::Within {
            centre: cell(5, 5),
            radius: 4,
        };

        assert_eq!(clue.weaken(100, 0), Ok(clue));
    }

    #[test]
    fn within_radius_saturates_at_u32_max() {
        let clue = Clue::Within {
            centre: cell(5, 5),
            radius: u32::MAX - 1,
        };

        assert_eq!(
            clue.weaken(100, 10),
            Ok(Clue::Within {
                centre: cell(5, 5),
                radius: u32::MAX,
            })
        );
    }

    #[test]
    fn within_centre_outside_map_returns_error() {
        let clue = Clue::Within {
            centre: cell(101, 0),
            radius: 4,
        };

        assert_eq!(clue.weaken(100, 2), Err(DefaultClueError::OutsideMap));
    }

    #[test]
    fn within_radius_larger_than_map_is_valid() {
        let clue = Clue::Within {
            centre: cell(0, 0),
            radius: 10,
        };

        assert_eq!(
            clue.weaken(5, 100),
            Ok(Clue::Within {
                centre: cell(0, 0),
                radius: 110,
            })
        );
    }

    // ---- Beyond ----

    #[test]
    fn beyond_decreases_radius() {
        let clue = Clue::Beyond {
            centre: cell(5, 5),
            radius: 10,
        };

        assert_eq!(
            clue.weaken(100, 3),
            Ok(Clue::Beyond {
                centre: cell(5, 5),
                radius: 7,
            })
        );
    }

    #[test]
    fn beyond_times_zero_returns_same_clue() {
        let clue = Clue::Beyond {
            centre: cell(5, 5),
            radius: 10,
        };

        assert_eq!(clue.weaken(100, 0), Ok(clue));
    }

    #[test]
    fn beyond_radius_saturates_at_zero() {
        let clue = Clue::Beyond {
            centre: cell(5, 5),
            radius: 2,
        };

        assert_eq!(
            clue.weaken(100, 10),
            Ok(Clue::Beyond {
                centre: cell(5, 5),
                radius: 0,
            })
        );
    }

    #[test]
    fn beyond_centre_outside_map_returns_error() {
        let clue = Clue::Beyond {
            centre: cell(101, 0),
            radius: 4,
        };

        assert_eq!(clue.weaken(100, 2), Err(DefaultClueError::OutsideMap));
    }

    // ---- HalfPlane ----

    #[test]
    fn half_plane_at_least_relaxes_downwards() {
        let clue = Clue::HalfPlane {
            axis: Axis::Q,
            bound: Bound::AtLeast(10),
        };

        assert_eq!(
            clue.weaken(15, 3),
            Ok(Clue::HalfPlane {
                axis: Axis::Q,
                bound: Bound::AtLeast(7),
            })
        );
    }

    #[test]
    fn half_plane_at_most_relaxes_upwards() {
        let clue = Clue::HalfPlane {
            axis: Axis::R,
            bound: Bound::AtMost(-10),
        };

        assert_eq!(
            clue.weaken(15, 3),
            Ok(Clue::HalfPlane {
                axis: Axis::R,
                bound: Bound::AtMost(-7),
            })
        );
    }

    #[test]
    fn half_plane_times_zero_returns_same_clue() {
        let clue = Clue::HalfPlane {
            axis: Axis::S,
            bound: Bound::AtLeast(-2),
        };

        assert_eq!(clue.weaken(15, 0), Ok(clue));
    }

    #[test]
    fn half_plane_relaxation_saturates_at_i32_limits() {
        let at_least = Clue::HalfPlane {
            axis: Axis::Q,
            bound: Bound::AtLeast(i32::MIN + 1),
        };

        let at_most = Clue::HalfPlane {
            axis: Axis::R,
            bound: Bound::AtMost(i32::MAX - 1),
        };

        assert_eq!(
            at_least.weaken(15, u32::MAX),
            Ok(Clue::HalfPlane {
                axis: Axis::Q,
                bound: Bound::AtLeast(i32::MIN),
            })
        );

        assert_eq!(
            at_most.weaken(15, u32::MAX),
            Ok(Clue::HalfPlane {
                axis: Axis::R,
                bound: Bound::AtMost(i32::MAX),
            })
        );
    }

    #[test]
    fn half_plane_outside_map_bound_is_still_valid() {
        let clue = Clue::HalfPlane {
            axis: Axis::Q,
            bound: Bound::AtLeast(100),
        };

        assert_eq!(
            clue.weaken(15, 10),
            Ok(Clue::HalfPlane {
                axis: Axis::Q,
                bound: Bound::AtLeast(90),
            })
        );
    }

    #[test]
    fn fully_relaxed_half_plane_covers_whole_map() {
        let map = create_empty_map(15);

        let total = true_cells(
            &map,
            Clue::Within {
                centre: cell(0, 0),
                radius: 15,
            },
        )
        .len();

        let at_least = Clue::HalfPlane {
            axis: Axis::Q,
            bound: Bound::AtLeast(100),
        };

        let at_most = Clue::HalfPlane {
            axis: Axis::S,
            bound: Bound::AtMost(-100),
        };

        let weak_at_least = at_least.weaken(map.radius(), u32::MAX).unwrap();
        let weak_at_most = at_most.weaken(map.radius(), u32::MAX).unwrap();

        assert_eq!(true_cells(&map, weak_at_least).len(), total);
        assert_eq!(true_cells(&map, weak_at_most).len(), total);
    }

    // ---- Nearer ----

    #[test]
    fn nearer_moves_b_along_its_direction() {
        let clue = Clue::Nearer {
            a: cell(0, 0),
            b: cell(4, 0),
        };

        assert_eq!(
            clue.weaken(100, 2),
            Ok(Clue::Nearer {
                a: cell(0, 0),
                b: cell(8, 0),
            })
        );
    }

    #[test]
    fn nearer_works_with_non_origin_reference() {
        let clue = Clue::Nearer {
            a: cell(3, -2),
            b: cell(5, -3),
        };

        assert_eq!(
            clue.weaken(100, 3),
            Ok(Clue::Nearer {
                a: cell(3, -2),
                b: cell(9, -5),
            })
        );
    }

    #[test]
    fn nearer_works_with_negative_direction() {
        let clue = Clue::Nearer {
            a: cell(0, 0),
            b: cell(-2, 0),
        };

        assert_eq!(
            clue.weaken(100, 3),
            Ok(Clue::Nearer {
                a: cell(0, 0),
                b: cell(-6, 0),
            })
        );
    }

    #[test]
    fn nearer_works_with_diagonal_direction() {
        let clue = Clue::Nearer {
            a: cell(0, 0),
            b: cell(2, -2),
        };

        assert_eq!(
            clue.weaken(100, 3),
            Ok(Clue::Nearer {
                a: cell(0, 0),
                b: cell(6, -6),
            })
        );
    }

    #[test]
    fn nearer_times_zero_and_one_return_times_too_low() {
        let clue = Clue::Nearer {
            a: cell(0, 0),
            b: cell(4, 0),
        };

        assert_eq!(clue.weaken(100, 0), Err(DefaultClueError::TimesTooLow));

        assert_eq!(clue.weaken(100, 1), Err(DefaultClueError::TimesTooLow));
    }

    #[test]
    fn nearer_times_two_is_valid() {
        let clue = Clue::Nearer {
            a: cell(0, 0),
            b: cell(4, 0),
        };

        assert_eq!(
            clue.weaken(100, 2),
            Ok(Clue::Nearer {
                a: cell(0, 0),
                b: cell(8, 0),
            })
        );
    }

    #[test]
    fn nearer_identical_coordinates_return_error() {
        let clue = Clue::Nearer {
            a: cell(2, 3),
            b: cell(2, 3),
        };

        // TimesTooLow takes precedence over SameCoordinates.
        assert_eq!(clue.weaken(100, 0), Err(DefaultClueError::TimesTooLow));

        assert_eq!(clue.weaken(100, 1), Err(DefaultClueError::TimesTooLow));

        assert_eq!(clue.weaken(100, 2), Err(DefaultClueError::SameCoordinates));
    }

    #[test]
    fn nearer_reference_outside_map_returns_error() {
        let clue = Clue::Nearer {
            a: cell(101, 0),
            b: cell(100, 0),
        };

        assert_eq!(clue.weaken(100, 2), Err(DefaultClueError::OutsideMap));
    }

    #[test]
    fn nearer_target_outside_map_returns_error() {
        let clue = Clue::Nearer {
            a: cell(0, 0),
            b: cell(101, 0),
        };

        assert_eq!(clue.weaken(100, 2), Err(DefaultClueError::OutsideMap));
    }

    #[test]
    fn nearer_new_cell_exactly_on_map_boundary_is_valid() {
        let clue = Clue::Nearer {
            a: cell(0, 0),
            b: cell(10, 0),
        };

        assert_eq!(
            clue.weaken(100, 10),
            Ok(Clue::Nearer {
                a: cell(0, 0),
                b: cell(100, 0),
            })
        );
    }

    #[test]
    fn nearer_new_cell_outside_map_returns_error() {
        let clue = Clue::Nearer {
            a: cell(0, 0),
            b: cell(10, 0),
        };

        assert_eq!(clue.weaken(100, 11), Err(DefaultClueError::OutsideMap));
    }

    #[test]
    fn nearer_off_center_new_cell_outside_map_returns_error() {
        let clue = Clue::Nearer {
            a: cell(-30, 10),
            b: cell(-28, 9),
        };

        // new_b = (-30 + 2t, 10 - t)
        assert_eq!(
            clue.weaken(100, 65),
            Ok(Clue::Nearer {
                a: cell(-30, 10),
                b: cell(100, -55),
            })
        );

        assert_eq!(clue.weaken(100, 66), Err(DefaultClueError::OutsideMap));
    }

    #[test]
    fn nearer_new_coordinates_overflow_i32_returns_error() {
        let clue = Clue::Nearer {
            a: cell(i32::MAX - 10, 0),
            b: cell(i32::MAX - 9, 0),
        };

        // Both input cells are valid for the supplied radius.
        // The generated q coordinate exceeds i32::MAX.
        assert_eq!(
            clue.weaken(u32::MAX, 20),
            Err(DefaultClueError::CoordinateOverflow)
        );
    }

    #[test]
    fn nearer_off_map_input_is_rejected_even_if_new_cell_would_be_inside() {
        let clue = Clue::Nearer {
            a: cell(150, 0),
            b: cell(140, 0),
        };

        // The generated b would be (130, 0), still outside.
        assert_eq!(clue.weaken(100, 2), Err(DefaultClueError::OutsideMap));

        // The generated b would be (10, 0), but a and b are initially
        // outside the map, so the clue is rejected before transformation.
        assert_eq!(clue.weaken(100, 14), Err(DefaultClueError::OutsideMap));
    }

    #[test]
    fn nearer_propagates_panic_from_is_within_radius() {
        let clue = Clue::Nearer {
            a: cell(0, 0),
            b: cell(i32::MIN, 0),
        };

        let result = std::panic::catch_unwind(|| {
            let _ = clue.weaken(u32::MAX, 2);
        });

        assert!(result.is_err());
    }
}
