//! Do not change these
#![deny(unsafe_code)]
#![deny(clippy::pedantic)]
#![deny(missing_docs)]

//! Round resolution views, action rejection reasons, and deterministic keyed collections.
//!
//! This module defines the read-only data structures exposed to individual ships
//! ([`ShipView`]) and team GUIs ([`SpectatorView`]), along with the [`KeyedSource`]
//! and [`EntityId`] traits that decouple consumers from each team's internal storage.
//!
//! # Key Concepts
//!
//! - **Rejections ([`Rejection`]):** Explains why a ship action
//!   failed during round resolution. Admiralty-specific failures are further detailed
//!   by [`MailRefused`] and [`RoundError`].
//! - **Views ([`ShipView`], [`SpectatorView`]):** Post-round snapshots
//!   for a single ship (including allied visibility) and for the GUI.
//! - **Deterministic storage ([`KeyedSource`], [`EntityId`]):** Trait abstractions
//!   allowing teams to back entity lookups with any deterministic container
//!   (such as fixed-size arrays or [`std::collections::BTreeMap`]).
//!
//! # Determinism
//!
//! All [`KeyedSource`] implementations **must** yield entries from [`KeyedSource::iter`]
//! in a deterministic, canonical key order. The [`PartialEq`] implementation on
//! `dyn KeyedSource` compares iterators element-by-element, so unordered
//! maps like [`std::collections::HashMap`] will cause equality checks to fail.
//!
//! # Examples
//!
//! Implementing [`KeyedSource`] for the team containers `ShipInformation` and
//! `IslandInformation`, both backed by fixed-size arrays:
//!
//! ```ignore
//! const ISLAND_NUMBER: usize = 8;
//! const SHIP_NUMBER: usize = 6;
//!
//! /// Fixed-size array indexed by [`ShipId::index`], guaranteeing O(1) lookup
//! /// and deterministic ascending key order. Values are wrapped in `Option<T>`
//! /// because a ship may lack data (e.g., no position once sunk).
//! #[derive(Clone, Debug, PartialEq)]
//! struct ShipInformation<T> {
//!     array_ship_id_indexed: [Option<T>; SHIP_NUMBER],
//! }
//!
//! /// Fixed-size array indexed by [`IslandId::index`]. Unlike ships, islands are
//! /// permanent map entities, so entries do not need an `Option` wrapper.
//! #[derive(Clone, Debug, PartialEq)]
//! struct IslandInformation<T> {
//!     array_island_id_indexed: [T; ISLAND_NUMBER],
//! }
//!
//! impl<T: Debug + Send> KeyedSource for ShipInformation<T> {
//!     type Key = ShipId;
//!     type Value = Option<T>;
//!
//!     fn iter(&self) -> Box<dyn Iterator<Item = (Self::Key, &Self::Value)> + '_ >{
//!         // `enumerate()` yields indices `0..SHIP_NUMBER` in canonical order,
//!         // satisfying the determinism contract required by `PartialEq`.
//!         Box::new(
//!             self.array_ship_id_indexed
//!                 .iter()
//!                 .enumerate()
//!                 .map(|(i, c)| (ShipId::from_index(i), c)),
//!         )
//!     }
//!
//!     // Panics if `key.index() >= SHIP_NUMBER`.
//!     fn get(&self, key: ShipId) -> &Option<T> {
//!         &self.array_ship_id_indexed[key.index()]
//!     }
//! }
//!
//! impl<T: Debug + Send> KeyedSource for IslandInformation<T> {
//!     type Key = IslandId;
//!     type Value = T;
//!
//!     fn iter(&self) -> Box<dyn Iterator<Item = (Self::Key, &Self::Value)> + '_ > {
//!         // Yields `(IslandId, &T)` pairs in ascending index order (`0..ISLAND_NUMBER`).
//!         Box::new(
//!             self.array_island_id_indexed
//!                 .iter()
//!                 .enumerate()
//!                 .map(|(i, c)| (IslandId::from_index(i), c)),
//!         )
//!     }
//!
//!     // Panics if `key.index() >= ISLAND_NUMBER`.
//!     fn get(&self, key: IslandId) -> &T {
//!         &self.array_island_id_indexed[key.index()]
//!     }
//! }
//! ```

mod rejections;
mod traits;
mod views;
mod report;

pub use rejections::{MailRefused, Rejection, RoundError};
pub use traits::{EntityId, KeyedSource};
pub use views::{ShipPosition, ShipStatus, ShipView, SpectatorView};
pub use report::{Report, Event};
