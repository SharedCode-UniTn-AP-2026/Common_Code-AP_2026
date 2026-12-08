//! Entity identifiers and deterministic keyed collections.

use shared::{IslandId, ShipId};
use std::fmt::Debug;

/// Converts an entity ID to a zero-based `usize` index and back.
///
/// [`index`](EntityId::index) must return consecutive indices (`0..N`),
/// and [`from_index`](EntityId::from_index) must reconstruct the original ID.
pub trait EntityId: Copy {
    /// Convert this entity identifier into a zero-based `usize` key index.
    fn index(self) -> usize;

    /// Construct an entity identifier from a zero-based `usize` array index.
    ///
    /// # Overflow Behavior
    ///
    /// Implementations backed by narrower integer types (such as `u8`) may truncate
    /// `idx` modulo `u8::MAX + 1` if `idx > usize::from(u8::MAX)`, producing a
    /// wrapped identifier rather than panicking.
    fn from_index(idx: usize) -> Self;
}

impl EntityId for ShipId {
    /// Convert this [`ShipId`] into its zero-based `usize` index (`self.0 as usize`).
    fn index(self) -> usize {
        self.0 as usize
    }

    /// Construct a [`ShipId`] from a zero-based `usize` index.
    ///
    /// Truncates `idx` via `idx as u8`; indices greater than `255` wrap modulo `256`
    /// without panicking.
    #[allow(clippy::cast_possible_truncation)]
    fn from_index(idx: usize) -> Self {
        ShipId(idx as u8)
    }
}

impl EntityId for IslandId {
    /// Convert this [`IslandId`] into its zero-based `usize` index (`self.0 as usize`).
    fn index(self) -> usize {
        self.0 as usize
    }

    /// Construct an [`IslandId`] from a zero-based `usize` index.
    ///
    /// Truncates `idx` via `idx as u8`; indices greater than `255` wrap modulo `256`
    /// without panicking.
    #[allow(clippy::cast_possible_truncation)]
    fn from_index(idx: usize) -> Self {
        IslandId(idx as u8)
    }
}

/// Read-only, deterministically ordered keyed collection indexed by an [`EntityId`].
///
/// Each team may implement this trait over its preferred backing container
/// (such as a fixed-size array or [`std::collections::BTreeMap`]).
///
/// # Contract
///
/// Implementations **must** iterate over entries in a deterministic
/// order (such as ascending [`EntityId::index`]). Unordered containers such as
/// [`std::collections::HashMap`] **must not** be used, because the [`PartialEq`]
/// implementation on `dyn KeyedSource` compares iterators element-by-element
/// via [`Iterator::eq`].
///
/// # Thread Safety
///
/// Implementations must be [`Send`], so that trait objects (such as [`ShipPosition`](crate::ShipPosition))
/// can be moved safely between threads.
pub trait KeyedSource: Debug + Send {
    /// Entity identifier type used as the lookup key.
    type Key: EntityId;

    /// Value type associated with each entity key.
    type Value;

    /// Return a boxed iterator yielding all `(Key, &Value)` pairs in deterministic order.
    fn iter(&self) -> Box<dyn Iterator<Item = (Self::Key, &Self::Value)> + '_>;

    /// Return a shared reference to the value stored for `key`.
    ///
    /// Implementations must accept every valid key within the collection's
    /// entity domain.
    ///
    /// # Panics
    ///
    /// Implementations backed by fixed-size arrays or slices will panic with an
    /// index-out-of-bounds error if `key.index()` exceeds the underlying storage length.
    fn get(&self, key: Self::Key) -> &Self::Value;
}

/// Compare two `dyn KeyedSource` trait objects for structural equality.
///
/// Two sources are equal if and only if [`KeyedSource::iter`] yields equal
/// `(K, &V)` pairs in the exact same order.
///
/// # Panics
///
/// May panic if either implementation's [`KeyedSource::iter`] panics.
impl<K, V> PartialEq for dyn KeyedSource<Key = K, Value = V>
where
    K: EntityId + PartialEq,
    V: PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        self.iter().eq(other.iter())
    }
}
