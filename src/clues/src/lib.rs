//! This crate defines the Clue that help the ship locate the treasure.
//! As per the protocol, a Clue is a predicate applied to cells. Geometrically a [`Clue`] describes a region of the map.
//! The ships must combine the different types of clues that they posses, intersect them and filter
//! out the faulty ones, in order to narrow down the possible location of the treasure.
//! The possible sources of a Clue are:
//! - an Island that may issue the same clue variant at different strength.
//! - a Ship that forged the clue to confuse ther others.
//!
//! This crate provides the following methods that all operate on the clues:
//! - [`Clue::holds`] tests whether a cell belongs to the map region produced by a Clue.
//! - [`Clue::weaken`] makes a clue less precise by producing a "weaker" version of it.
//! - [`Clue::is_weaker_than`] compares two clues of the same kind.

// TODO: logs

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
    /// The treasure is no further than `radius` from `centre` (inclusive).
    /// Produces a disc, while excluding a ring. Everything within the disc satisfies this variant.
    Within {
        /// Centre of the region.
        centre: Cell,
        /// Largest distance from `centre` that still satisfies the clue.
        radius: u32,
    },
    /// The treasure is further than `radius` from `centre` (strictly).
    /// Excludes a disc from the map, producing a ring. Everything beyond the excluded disc satisfies this variant.
    Beyond {
        /// Centre of the excluded region.
        centre: Cell,
        /// Largest distance from `centre` that does *not* satisfy the clue.
        radius: u32,
    },
    /// The treasure's coordinate on `axis` satisfies `bound`.
    /// Produces a half-plane that splits the map with a straight line on one of the axes.
    HalfPlane {
        /// Coordinate the bound applies to.
        axis: Axis,
        /// Inclusive lower or upper limit on that coordinate.
        bound: Bound,
    },
    /// The treasure is strictly closer to `a` than to `b`.
    /// Interestingly enough, this also produces a half-plane, by separating the map with a perpendicular
    /// bisector defined on the line between `a` and `b`.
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

/// An inclusive limit on a coordinate value.
/// Used only by [`Clue::HalfPlane`].
impl Display for Axis {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let str = match self {
            Axis::Q => "Q",
            Axis::R => "R",
            Axis::S => "S",
        };

        write!(f, "{str}")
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
        let str = match self {
            Bound::AtLeast(n) => format!("at least {n}"),
            Bound::AtMost(n) => format!("at most {n}"),
        };

        write!(f, "{str}")
    }
}

impl Bound {
    /// Relax this bound by the specified amount, making it less restrictive.
    ///
    /// - [`Bound::AtLeast`]: decreases the minimum coordinate value by `amount`,
    ///   saturating at `i32::MIN = 0`.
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

// internal helper for the weaken that needs to check if the nearer produces new_b within the map
fn is_within_radius(cell: Cell, radius: u32) -> bool {
    let origin = Cell { q: 0, r: 0 };
    let Cell { q, r } = cell;
    // the && chain prevents a panic inside distance when it calls .s()
    // because it would short circuit on the earlier comparisons first
    q.unsigned_abs() <= radius && r.unsigned_abs() <= radius && origin.distance(cell) <= radius
}

/// Errors that can occur when weakening a clue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WeakenError {
    /// The new Nearer cell coordinates cannot be represented by `i32`.
    CoordinateOverflow,

    /// The new Nearer cell is outside the map.
    OutsideMap,

    ///The times parameter is less than 2.
    TimesTooLow,

    ///Nearer clue cells have identical coordinates.
    SameCoordinates,
}

impl std::fmt::Display for WeakenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WeakenError::CoordinateOverflow => {
                write!(f, "Nearer coordinates exceed the i32 range")
            }
            WeakenError::OutsideMap => {
                write!(f, "Nearer cell is outside the map")
            }
            WeakenError::TimesTooLow => {
                write!(f, "Times parameter is less than 2")
            }
            WeakenError::SameCoordinates => {
                write!(f, "Nearer clue cells have identical coordinates")
            }
        }
    }
}

impl std::error::Error for WeakenError {}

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
    /// This method performs the transformation without evaluating whether
    /// the resulting clue is useful or has any matching cells. Only `Nearer`
    /// checks whether its newly generated cell is representable and within
    /// the map, since it creates an actual map coordinate. The other variants
    /// modify their bounds and intentionally saturate instead of validating
    /// their usefulness against the map.
    ///
    /// A successful result does not necessarily mean that the clue became
    /// strictly weaker: the original clue may be returned unchanged or
    /// a bound may already have reached its saturation limit.
    ///
    /// # Errors
    ///
    /// Returns `WeakenError::CoordinateOverflow` if weakening `Nearer`
    /// produces coordinates outside the `i32` range.
    ///
    /// Returns `WeakenError::OutsideMap` if the new `Nearer` cell is
    /// outside the map.
    ///
    /// Returns `WeakenError::TimesTooLow` if the `times` parameter is less than 2.
    ///
    /// Returns `WeakenError::SameCoordinates` if the `times` clue a is equal to b.
    pub fn weaken(self, map_radius: u32, times: u32) -> Result<Clue, WeakenError> {
        match self {
            Clue::Within { centre, radius } => Ok(Clue::Within {
                centre,
                radius: radius.saturating_add(times),
            }),

            Clue::Beyond { centre, radius } => Ok(Clue::Beyond {
                centre,
                radius: radius.saturating_sub(times),
            }),

            Clue::HalfPlane { axis, bound } => Ok(Clue::HalfPlane {
                axis,
                bound: bound.relax(times),
            }),

            Clue::Nearer { a, b } => {
                // The time parameter must be at least 2.
                if times < 2 {
                    return Err(WeakenError::TimesTooLow);
                }

                // Identical coordinates cannot be scaled in any direction.
                if a == b {
                    return Err(WeakenError::SameCoordinates);
                }

                // Use i128 to safely handle multiplication and addition.
                let k = i128::from(times);

                let dir_q = i128::from(b.q) - i128::from(a.q);
                let dir_r = i128::from(b.r) - i128::from(a.r);

                let new_q = i128::from(a.q) + k * dir_q;
                let new_r = i128::from(a.r) + k * dir_r;

                // Convert back to i32, returning an error if coordinates overflow.
                let q = i32::try_from(new_q).map_err(|_| WeakenError::CoordinateOverflow)?;

                let r = i32::try_from(new_r).map_err(|_| WeakenError::CoordinateOverflow)?;

                let new_b = Cell { q, r };

                // The new cell must be within the map.
                if !is_within_radius(new_b, map_radius) {
                    return Err(WeakenError::OutsideMap);
                }

                Ok(Clue::Nearer { a, b: new_b })
            }
        }
    }

    /// Return whether self is strictly weaker than other, meaning every cell
    /// that satisfies other also satisfies self, but not the other way around.
    /// Equal clues are not weaker than each other, so the result is false.
    /// Mainly intended fro the ships that want to understand if a clue received from an Island is better than the
    /// last one issued by the same Island
    ///
    /// Two clues are comparable when they have the same kind and the same 'base':
    /// - [`Clue::Within`]: same centre, the larger radius is weaker.
    /// - [`Clue::Beyond`]: same centre, the smaller radius is weaker.
    /// - [`Clue::HalfPlane`]: same axis and bound kind, a lower `AtLeast`
    ///   or a higher `AtMost` is weaker.
    /// - [`Clue::Nearer`]: same a, the clue whose b is further from a is weaker.
    ///
    /// # Errors
    ///
    /// Returns an error if the clues are of different kinds, or if they are of the
    /// same kind but have different centre`s (or `a cells), different axis
    /// values, or different bound kinds.
    pub fn is_weaker_than(self, other: Clue) -> Result<bool, String> {
        match (self, other) {
            //Two within clues
            (Clue::Within { centre: c1, radius: r1 }, Clue::Within { centre: c2, radius: r2 }) if c1 == c2 => {
                Ok(r1 > r2)
            }

            //Two beyond clues
            (Clue::Beyond { centre: c1, radius: r1 }, Clue::Beyond { centre: c2, radius: r2 }) if c1 == c2 => {
                Ok(r1 < r2)
            }

            //Two halfplane clues
            (Clue::HalfPlane { axis: a1, bound: b1 }, Clue::HalfPlane { axis: a2, bound: b2 }) if a1 == a2 => {
                match (b1, b2) {
                    (AtLeast(first), AtLeast(second)) => Ok(first < second),
                    (AtMost(first), AtMost(second)) => Ok(first > second),
                    _ => Err("The two Clues are not compatible".into()),
                }
            }

            //Two nearer clues
            (Clue::Nearer { a: a1, b: b1 }, Clue::Nearer { a: a2, b: b2 }) if a1 == a2 => {
                Ok(a1.distance(b1) > a1.distance(b2))
            }

            _ => Err("can't compare the two clues".into()),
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
