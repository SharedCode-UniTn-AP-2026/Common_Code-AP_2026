//! This crate defines the different types of clues that ships can use
//! to locate the treasure.
//!
//! According to the protocol, a [`Clue`] is a predicate applied to map
//! cells. Geometrically, each clue describes a region of the map.
//!
//! Ships can combine multiple clues by intersecting their corresponding
//! regions, narrowing down the possible location of the treasure.
//! Since some clues may be forged by other ships, their consistency
//! must also be evaluated.
//!
//! This crate provides the following methods that all operate on the clues:
//! - [`Clue::holds`] tests whether a cell belongs to the map region produced by a Clue.
//! - [`Clue::weaken`] makes a clue less precise by producing a "weaker" version of it.
//! - [`Clue::is_weaker_than`] compares two clues of the same kind.

#![deny(unsafe_code)]
#![deny(clippy::pedantic)]
#![deny(missing_docs)]

use std::fmt::Display;

use crate::Bound::{AtLeast, AtMost};

use geometry::Cell;

/// A hint about the treasure's location, expressed as a region of the map.
#[non_exhaustive]
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub enum Clue {
    /// The treasure is at most `radius` units away from `centre`.
    /// Defines a disc containing all cells whose distance from `centre`
    /// is less than or equal to `radius`.
    Within {
        /// Centre of the region.
        centre: Cell,
        /// Largest distance from `centre` that still satisfies the clue.
        radius: u32,
    },
    /// The treasure is strictly farther than `radius` units from `centre`.
    /// Defines the region outside the excluded disc, containing all cells
    /// whose distance from `centre` is greater than `radius`.
    Beyond {
        /// Centre of the excluded region.
        centre: Cell,
        /// Largest distance from `centre` that does *not* satisfy the clue.
        radius: u32,
    },
    /// The treasure's coordinate along `axis` satisfies `bound`.
    /// Defines a half-plane by applying an inclusive lower or upper
    /// bound to the selected coordinate.
    HalfPlane {
        /// Coordinate the bound applies to.
        axis: Axis,
        /// Inclusive lower or upper limit on that coordinate.
        bound: Bound,
    },
    /// The treasure is strictly closer to `a` than to `b`.
    /// Defines the region of the map containing all cells whose hexagonal
    /// distance from `a` is smaller than their distance from `b`.
    Nearer {
        /// The cell the treasure is closer to.
        a: Cell,
        /// The cell the treasure is further from.
        b: Cell,
    },
}

/// One of the three coordinates of a hexagonal cell.
/// Used only by [`Clue::HalfPlane`].
#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub enum Axis {
    /// The `q` coordinate.
    Q,
    /// The `r` coordinate.
    R,
    /// The derived `s = -q - r` coordinate.
    S,
}

/// Formats an axis as its corresponding coordinate label (`Q`, `R`, or `S`).
impl Display for Axis {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Axis::Q => write!(f, "Q"),
            Axis::R => write!(f, "R"),
            Axis::S => write!(f, "S"),
        }
    }
}

/// An inclusive limit on a coordinate value.
/// Used only by [`Clue::HalfPlane`].
#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub enum Bound {
    /// The coordinate must be greater than or equal to the value.
    AtLeast(i32),
    /// The coordinate must be less than or equal to the value.
    AtMost(i32),
}

impl Display for Bound {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Bound::AtLeast(n) => write!(f, "at least {n}"),
            Bound::AtMost(n) => write!(f, "at most {n}"),
        }
    }
}

impl Bound {
    /// Relax this bound by the specified amount, making it less restrictive.
    ///
    /// - [`Bound::AtLeast`]: decreases the minimum coordinate value by `amount`,
    ///   saturating at `i32::MIN`.
    /// - [`Bound::AtMost`]: increases the maximum coordinate value by `amount`,
    ///   saturating at `i32::MAX`.
    ///
    /// If `amount` exceeds `i32::MAX`, it is treated as `i32::MAX`.
    fn relax(self, amount: u32) -> Bound {
        let a = i32::try_from(amount).unwrap_or(i32::MAX);
        match self {
            AtLeast(n) => AtLeast(n.saturating_sub(a)),
            AtMost(n) => AtMost(n.saturating_add(a)),
        }
    }
}

/// internal helper for [`weaken`] that needs to check if `Clue::Nearer` produces `new_b` within `radius`
///
/// # Panics
///
/// Panics if [`Cell::distance`] panics
fn is_within_radius(cell: Cell, radius: u32) -> bool {
    let origin = Cell { q: 0, r: 0 };
    let Cell { q, r } = cell;

    // The && chain short-circuits before calling distance() if either
    // coordinate exceeds the radius, avoiding some possible overflows in s().
    q.unsigned_abs() <= radius && r.unsigned_abs() <= radius && origin.distance(cell) <= radius
}

/// Returns whether `b1` and `b2` lie on the same ray starting from `a`.
fn same_direction(a: Cell, b1: Cell, b2: Cell) -> bool {
    let v1_q = i128::from(b1.q) - i128::from(a.q);
    let v1_r = i128::from(b1.r) - i128::from(a.r);

    let v2_q = i128::from(b2.q) - i128::from(a.q);
    let v2_r = i128::from(b2.r) - i128::from(a.r);

    // Cross product (prodotto scalare): zero means that the vectors are collinear (parallel).
    let cross_product = v1_q * v2_r - v1_r * v2_q;

    // Dot product (prodotto vettoriale): positive means that the vectors point in the same direction.
    let dot_product = v1_q * v2_q + v1_r * v2_r;

    cross_product == 0 && dot_product > 0
}

/// Errors that can occur when weakening a clue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum DefaultClueError {
    /// The resulting `Nearer` cell coordinates cannot be represented
    /// as `i32` values.
    CoordinateOverflow,

    /// A reference or generated cell required by the weakening operation
    /// is outside the map.
    OutsideMap,

    /// The `times` parameter is less than 2 when weakening a `Nearer` clue.
    TimesTooLow,

    /// The reference cell `a` and target cell `b` of a `Nearer` clue
    /// have identical coordinates.
    SameCoordinates,

    /// The clues cannot be compared because they have different kinds.
    DifferentKinds,

    /// The clues have different reference cells.
    DifferentReferenceCells,

    /// The `HalfPlane` clues have different axes.
    DifferentAxes,

    /// The `HalfPlane` clues use different bound types (`AtLeast` and `AtMost`).
    DifferentBoundKinds,

    /// The target cells of the `Nearer` clues do not lie on the same ray
    /// starting from their common reference cell.
    DifferentDirections,
}

impl std::fmt::Display for DefaultClueError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DefaultClueError::CoordinateOverflow => {
                write!(f, "Nearer coordinates exceed the i32 range")
            }
            DefaultClueError::OutsideMap => {
                write!(f, "A required cell is outside the map")
            }
            DefaultClueError::TimesTooLow => {
                write!(f, "Times parameter is less than 2")
            }
            DefaultClueError::SameCoordinates => {
                write!(f, "Nearer clue cells have identical coordinates")
            }
            DefaultClueError::DifferentKinds => {
                write!(f, "Clues have different kinds")
            }
            DefaultClueError::DifferentReferenceCells => {
                write!(f, "Clues have different reference cells")
            }
            DefaultClueError::DifferentAxes => {
                write!(f, "HalfPlane clues have different axes")
            }
            DefaultClueError::DifferentBoundKinds => {
                write!(f, "HalfPlane clues have different bound kinds")
            }
            DefaultClueError::DifferentDirections => {
                write!(f, "Nearer clues point in different directions")
            }
        }
    }
}

impl std::error::Error for DefaultClueError {}

impl Clue {
    /// Return whether this clue is consistent with the treasure being in `cell`.
    ///
    /// A clue holds if the cell satisfies the condition represented by the clue:
    /// - [`Clue::Within`]: the cell is at most `radius` distance from `centre`.
    /// - [`Clue::Beyond`]: the cell is more than `radius` distance from `centre`.
    /// - [`Clue::HalfPlane`]: the cell's coordinate along `axis` satisfies `bound`.
    /// - [`Clue::Nearer`]: the cell is strictly closer to `a` than to `b`.
    /// # Panics
    ///
    /// May panic if a coordinate is close to the limits of `i32`, as
    /// [`Cell::s`] and [`Cell::distance`] do. This never happens for cells inside a map.
    #[must_use]
    pub fn holds(self, cell: Cell) -> bool {
        match self {
            Clue::Within { centre, radius } => cell.distance(centre) <= radius,
            // strict > here is intentional to avoid overlap with Within
            Clue::Beyond { centre, radius } => cell.distance(centre) > radius,
            Clue::HalfPlane { axis, bound } => {
                let v = match axis {
                    Axis::Q => cell.q,
                    Axis::R => cell.r,
                    Axis::S => cell.s(),
                };
                match bound {
                    Bound::AtLeast(k) => v >= k,
                    Bound::AtMost(k) => v <= k,
                }
            }
            Clue::Nearer { a, b } => cell.distance(a) < cell.distance(b),
        }
    }

    /// Applies a weakening transformation to this clue.
    ///
    /// Mainly designed for Islands, but may be used by any component with
    /// access to `map_radius`.
    ///
    /// The operation depends on the clue type:
    /// - [`Clue::Within`]: increases the radius by `times`, saturating at `u32::MAX`.
    /// - [`Clue::Beyond`]: decreases the radius by `times`, saturating at `0`.
    /// - [`Clue::HalfPlane`]: relaxes the coordinate bound by `times`, saturating
    ///   at the corresponding `i32` limit.
    /// - [`Clue::Nearer`]: moves `b` farther from `a` along the direction from `a`
    ///   to `b`, using `times` as a multiplication factor for their
    ///   coordinate difference.
    ///
    /// The `map_radius` parameter is used to validate the map coordinates
    /// referenced by the clue:
    /// - [`Clue::Within`] and [`Clue::Beyond`] require their centre to be within
    ///   the map.
    /// - [`Clue::Nearer`] requires both `a` and `b`, as well as the newly
    ///   generated cell, to be within the map.
    /// - [`Clue::HalfPlane`] does not require map-coordinate validation, since
    ///   its axis and bound define a valid half-plane even when the bound lies
    ///   outside the map's coordinate range.
    ///
    /// This method does not evaluate whether the resulting clue is useful or
    /// has any matching cells. In particular, a [`Clue::Within`] radius greater
    /// than `map_radius` is valid, even if it includes the entire map. Similarly,
    /// a [`Clue::HalfPlane`] bound outside the map's coordinate range is valid,
    /// although it may provide little or no information.
    ///
    /// A successful result does not necessarily mean that the clue became
    /// strictly weaker: the original clue may be returned unchanged or
    /// a bound may already have reached its saturation limit.
    ///
    /// # Errors
    ///
    /// Returns [`DefaultClueError::CoordinateOverflow`] if weakening [`Clue::Nearer`]
    /// produces coordinates outside the `i32` range.
    ///
    /// Returns [`DefaultClueError::OutsideMap`] if a required reference or generated
    /// cell is outside the map.
    ///
    /// Returns [`DefaultClueError::TimesTooLow`] if `times` is less than `2`
    /// when weakening a [`Clue::Nearer`] clue.
    ///
    /// Returns [`DefaultClueError::SameCoordinates`] if the reference cell `a`
    /// and target cell `b` of a [`Clue::Nearer`] clue are identical.
    ///
    /// # Panics
    ///
    /// Panics if [`is_within_radius`] panics
    pub fn weaken(self, map_radius: u32, times: u32) -> Result<Clue, DefaultClueError> {
        match self {
            Clue::Within { centre, radius } => {
                // The centre must be within the map.
                if !is_within_radius(centre, map_radius) {
                    return Err(DefaultClueError::OutsideMap);
                }

                Ok(Clue::Within {
                    centre,
                    radius: radius.saturating_add(times),
                })
            }
            Clue::Beyond { centre, radius } => {
                // The centre must be within the map.
                if !is_within_radius(centre, map_radius) {
                    return Err(DefaultClueError::OutsideMap);
                }

                Ok(Clue::Beyond {
                    centre,
                    radius: radius.saturating_sub(times),
                })
            }

            Clue::HalfPlane { axis, bound } => Ok(Clue::HalfPlane {
                axis,
                bound: bound.relax(times),
            }),

            Clue::Nearer { a, b } => {
                // The time parameter must be at least 2.
                if times < 2 {
                    return Err(DefaultClueError::TimesTooLow);
                }

                // Identical coordinates cannot define a direction.
                if a == b {
                    return Err(DefaultClueError::SameCoordinates);
                }

                // Both cells must be within the map.
                if !is_within_radius(a, map_radius) || !is_within_radius(b, map_radius) {
                    return Err(DefaultClueError::OutsideMap);
                }

                // Use i128 to safely handle multiplication and addition.
                let k = i128::from(times);

                let dir_q = i128::from(b.q) - i128::from(a.q);
                let dir_r = i128::from(b.r) - i128::from(a.r);

                let new_q = i128::from(a.q) + k * dir_q;
                let new_r = i128::from(a.r) + k * dir_r;

                // Convert back to i32, returning an error if coordinates overflow.
                let q = i32::try_from(new_q).map_err(|_| DefaultClueError::CoordinateOverflow)?;

                let r = i32::try_from(new_r).map_err(|_| DefaultClueError::CoordinateOverflow)?;

                let new_b = Cell { q, r };

                // The new cell must be within the map.
                if !is_within_radius(new_b, map_radius) {
                    return Err(DefaultClueError::OutsideMap);
                }
                Ok(Clue::Nearer { a, b: new_b })
            }
        }
    }

    /// Returns whether `self` is strictly weaker than `other`, meaning every cell
    /// that satisfies `other` also satisfies `self`, but not necessarily the
    /// other way around.
    ///
    /// Equal clues are not strictly weaker than each other, so the result is
    /// `false`.
    ///
    /// Mainly intended for ships that need to determine whether a clue received
    /// from an island is weaker than the previously received clue from the same
    /// island.
    ///
    /// Two clues are comparable only when they have the same kind and compatible
    /// reference values:
    /// - [`Clue::Within`]: both clues must have the same centre; the larger radius
    ///   is weaker.
    /// - [`Clue::Beyond`]: both clues must have the same centre; the smaller radius
    ///   is weaker.
    /// - [`Clue::HalfPlane`]: both clues must have the same axis and bound kind;
    ///   a lower `AtLeast` or a higher `AtMost` is weaker.
    /// - [`Clue::Nearer`]: both clues must have the same reference cell `a`, and
    ///   their target cells `b1` and `b2` must lie on the same ray starting from
    ///   `a`. The clue whose target cell is farther from `a` is considered weaker.
    ///
    /// For [`Clue::Nearer`], the target cells must also be distinct from their
    /// respective reference cells. Otherwise, the comparison is invalid.
    ///
    /// # Errors
    ///
    /// Returns [`DefaultClueError::DifferentKinds`] if the clues have different kinds.
    ///
    /// Returns [`DefaultClueError::DifferentReferenceCells`] if two [`Clue::Within`]
    /// or [`Clue::Beyond`] clues have different centres, or if two
    /// [`Clue::Nearer`] clues have different reference cells.
    ///
    /// Returns [`DefaultClueError::DifferentAxes`] if two [`Clue::HalfPlane`] clues
    /// have different axes.
    ///
    /// Returns [`DefaultClueError::DifferentBoundKinds`] if two [`Clue::HalfPlane`]
    /// clues use different bound kinds (`AtLeast` and `AtMost`).
    ///
    /// Returns [`DefaultClueError::SameCoordinates`] if either [`Clue::Nearer`] clue
    /// has identical reference and target cells.
    ///
    /// Returns [`DefaultClueError::DifferentDirections`] if the target cells of two
    /// [`Clue::Nearer`] clues do not lie on the same ray starting from their
    /// common reference cell.
    pub fn is_weaker_than(self, other: Clue) -> Result<bool, DefaultClueError> {
        match (self, other) {
            //Two within clues
            (
                Clue::Within {
                    centre: c1,
                    radius: r1,
                },
                Clue::Within {
                    centre: c2,
                    radius: r2,
                },
            ) => {
                if c1 != c2 {
                    return Err(DefaultClueError::DifferentReferenceCells);
                }
                Ok(r1 > r2)
            }

            //Two beyond clues
            (
                Clue::Beyond {
                    centre: c1,
                    radius: r1,
                },
                Clue::Beyond {
                    centre: c2,
                    radius: r2,
                },
            ) => {
                if c1 != c2 {
                    return Err(DefaultClueError::DifferentReferenceCells);
                }
                Ok(r1 < r2)
            }

            //Two halfplane clues
            (
                Clue::HalfPlane {
                    axis: a1,
                    bound: b1,
                },
                Clue::HalfPlane {
                    axis: a2,
                    bound: b2,
                },
            ) => {
                if a1 != a2 {
                    return Err(DefaultClueError::DifferentAxes);
                }

                match (b1, b2) {
                    (AtLeast(first), AtLeast(second)) => Ok(first < second),
                    (AtMost(first), AtMost(second)) => Ok(first > second),

                    _ => Err(DefaultClueError::DifferentBoundKinds),
                }
            }

            //Two nearer clues
            (Clue::Nearer { a: a1, b: b1 }, Clue::Nearer { a: a2, b: b2 }) => {
                if a1 != a2 {
                    return Err(DefaultClueError::DifferentReferenceCells);
                }

                if a1 == b1 || a2 == b2 {
                    return Err(DefaultClueError::SameCoordinates);
                }

                if !same_direction(a1, b1, b2) {
                    return Err(DefaultClueError::DifferentDirections);
                }

                Ok(a1.distance(b1) > a1.distance(b2))
            }

            // Clues of different kinds
            _ => Err(DefaultClueError::DifferentKinds),
        }
    }
}

impl Display for Clue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let str = match self {
            Clue::Within { centre, radius } => format!(
                "The treasure is within {} units of ({},{},{}) cell",
                radius,
                centre.q,
                centre.r,
                centre.s(),
            ),
            Clue::Beyond { centre, radius } => format!(
                "The treasure is beyond {} units from the ({},{},{}) cell",
                radius,
                centre.q,
                centre.r,
                centre.s(),
            ),
            Clue::HalfPlane { axis, bound } => {
                format!("The treasure is {bound} on the {axis} axis")
            }
            Clue::Nearer { a, b } => format!(
                "The treasure is nearer to ({}, {}, {}) than to ({}, {}, {})",
                a.q,
                a.r,
                a.s(),
                b.q,
                b.r,
                b.s()
            ),
        };

        write!(f, "{str}")
    }
}

#[cfg(test)]
mod tests;
