//! Post-round snapshots exposed to individual ships and to team GUIs.

use crate::report::Report;
use crate::traits::KeyedSource;
use clues::Clue;
use geometry::Cell;
use shared::{Round, ShipId};
use std::collections::BTreeSet;

/// Operational state of a ship after a round has been resolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShipStatus {
    /// An afloat ship sending actions is considered.
    Afloat {
        /// Current grid coordinates where the ship is located and rendered.
        position: Cell,
        /// Remaining structural hull points; reaching `0` sinks the ship.
        hull: u32,
        /// Whether the ship is currently moored at an island berth (`true`) or at sea (`false`).
        moored: bool,
        /// Identifier of the ship's current ally, if any (e.g., for shared vision or team coloring).
        ally: Option<ShipId>,
        /// Set of [`Clue`]s currently held by this ship, usable for live scoreboard tracking.
        owned_clues: BTreeSet<Clue>,
    },
    /// A sunk ship sending actions is not considered.
    Sunk {
        /// The [`Round`] in which the ship sank.
        sunk_round: Round,
        /// Number of full-strength clues carried by the ship at the moment it sank.
        full_strength_clues_at_sinking: usize,
    },
}

/// Thread-safe, read-only trait object mapping each [`ShipId`] to an `Option<T>`.
/// As you can see in our example, you can also use a `dyn KeyedSource` to map
/// each [`IslandId`](shared::IslandId) to a value since it implements [`EntityId`](crate::EntityId).
///
/// Used in [`SpectatorView`] and in [`ShipView`] to abstract over each team's concrete storage
/// container while preserving deterministic iteration. `Send` compatibility is
/// guaranteed by the [`Send`] supertrait of [`KeyedSource`].
pub type ShipInfo<T> = dyn KeyedSource<Key = ShipId, Value = Option<T>>;

/// Post-round snapshot visible to a single ship.
///
/// Includes all ships observed directly by the ship and its ally
#[derive(Debug)]
pub struct ShipView {
    /// `Some(Cell)` for each ship visible to the ship and its ally, None if not visible.
    pub ship_position: Box<ShipInfo<Cell>>,
    /// Updated operational state of the ship after the round.
    pub ship_status: ShipStatus,
}

/// Compares two [`ShipView`]s field by field.
///
/// Two views are equal if and only if `ship_position` and `ship_status`
/// are equal.
/// Basically what a `#[derive(PartialEq)]` would produce.
impl PartialEq for ShipView {
    fn eq(&self, other: &Self) -> bool {
        self.ship_position.as_ref() == other.ship_position.as_ref() && self.ship_status == other.ship_status
    }
}

/// Complete post-round game state snapshot exposed to a team's GUI.
///
/// The static archipelago map is intentionally excluded; the cartographer (itself or via harness)
/// retrieves it once via the `map` function on the `Chart` trait.
///
/// Equality is implemented manually; otherwise you will encounter a known
/// [Compiler Bug, issue #67369](https://github.com/rust-lang/rust/issues/67369)
/// when comparing two `Box<dyn KeyedSource>` values `a` and `b` with `assert_eq!(a, b)`.
/// Even with [`PartialEq`] manually implemented for [`SpectatorView`], tests comparing
/// two `Box<dyn KeyedSource>` values directly must dereference them (`assert_eq!(*a, *b)`).
#[derive(Debug)]
pub struct SpectatorView {
    /// Current grid [`Cell`] of each ship (`None` if sunk), used to render ships on the map.
    pub ship_position: Box<ShipInfo<Cell>>,
    /// Per-ship [`ShipView`] snapshots, allowing the GUI to highlight each ship's visible enemies and also their state.
    pub ship_views: Box<ShipInfo<ShipView>>,
    /// Ordered sequence of round reports recording actions and events observed by ships.
    pub events: Vec<Report>,
}

/// Compares two [`SpectatorView`]s field by field.
///
/// Two views are equal if and only if `ship_position`, `ship_views` and `events`
/// are equal, each compared through the [`PartialEq`] implementation on
/// `dyn KeyedSource`. Basically what a `#[derive(PartialEq)]` would produce.
impl PartialEq for SpectatorView {
    fn eq(&self, other: &Self) -> bool {
        self.ship_position.as_ref() == other.ship_position.as_ref()
            && self.ship_views.as_ref() == other.ship_views.as_ref()
            && self.events == other.events
    }
}
