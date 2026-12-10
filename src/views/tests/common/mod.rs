#![allow(dead_code)]

use ap_2026_common_code_views::{EntityId, KeyedSource};
use shared::ShipId;
use std::collections::BTreeMap;
use std::fmt::Debug;

/// Compile-time assertion that `T` implements [`Debug`].
///
/// The function has no runtime effect; it fails to compile when the bound is
/// not satisfied.
pub fn assert_debug<T: std::fmt::Debug>() {}

/// Compile-time assertion that `T` implements [`Copy`].
///
/// The function has no runtime effect; it fails to compile when the bound is
/// not satisfied.
pub fn assert_copy<T: Copy>() {}

/// Compile-time assertion that `T` implements [`Clone`].
///
/// The function has no runtime effect; it fails to compile when the bound is
/// not satisfied.
pub fn assert_clone<T: Clone>() {}

/// Compile-time assertion that `T` implements [`Eq`].
///
/// The function has no runtime effect; it fails to compile when the bound is
/// not satisfied.
pub fn assert_eq_trait<T: Eq>() {}

/// Compile-time assertion that `T` implements [`Send`].
///
/// The function has no runtime effect; it fails to compile when the bound is
/// not satisfied.
pub fn assert_send<T: Send>() {}

/// Test double for [`KeyedSource`] backed by a fixed-size array.
///
/// Entry `i` is exposed under key `ShipId(i)`, and iteration yields entries in
/// ascending key order.
///
/// # Panics
///
/// Iterating the iterator returned by [`KeyedSource::iter`] panics when `N` is
/// greater than 256, because indices above `u8::MAX` cannot be represented by
/// [`ShipId`].
#[derive(Debug)]
pub struct ArraySource<T, const N: usize> {
    entries: [Option<T>; N],
}

impl<T, const N: usize> ArraySource<T, N> {
    /// Builds a source whose entry `i` is keyed by `ShipId(i)`.
    pub fn new(entries: [Option<T>; N]) -> Self {
        Self { entries }
    }
}

impl<T: Debug + Send, const N: usize> KeyedSource for ArraySource<T, N> {
    type Key = ShipId;
    type Value = Option<T>;

    /// Iterates over all entries in ascending [`ShipId`] order.
    ///
    /// # Panics
    ///
    /// Panics when consumed if `N > 256`, because an index above `255` cannot
    /// be converted to a [`ShipId`].
    fn iter(&self) -> Box<dyn Iterator<Item = (ShipId, &Option<T>)> + '_> {
        Box::new(self.entries.iter().enumerate().map(|(index, value)| {
            // Here we use u8 because the official implementation of ShipId is u8.
            let id = u8::try_from(index).expect("test source has at most 256 entries");
            (ShipId(id), value)
        }))
    }

    /// Returns the entry stored at `key`.
    ///
    /// # Panics
    ///
    /// Panics if `key.index() >= N`.
    fn get(&self, key: ShipId) -> &Option<T> {
        &self.entries[key.index()]
    }
}

/// Test double for [`KeyedSource`] backed by a [`BTreeMap`].
///
/// Iteration yields entries in ascending [`ShipId`] order.
#[derive(Debug)]
pub struct MapSource<T> {
    entries: BTreeMap<ShipId, Option<T>>,
}

impl<T> MapSource<T> {
    /// Builds a source from `(ShipId, value)` pairs.
    ///
    /// If the iterator contains duplicate keys, the last value for a key wins,
    /// matching [`BTreeMap`]'s collection behavior.
    pub fn new(entries: impl IntoIterator<Item = (ShipId, Option<T>)>) -> Self {
        Self {
            entries: entries.into_iter().collect(),
        }
    }
}

impl<T: Debug + Send> KeyedSource for MapSource<T> {
    type Key = ShipId;
    type Value = Option<T>;

    /// Iterates over all entries in ascending [`ShipId`] order.
    fn iter(&self) -> Box<dyn Iterator<Item = (ShipId, &Option<T>)> + '_> {
        Box::new(self.entries.iter().map(|(key, value)| (*key, value)))
    }

    /// Returns the entry stored at `key`.
    ///
    /// # Panics
    ///
    /// Panics if `key` is absent from the map.
    fn get(&self, key: ShipId) -> &Option<T> {
        self.entries.get(&key).expect("failed to get requested key")
    }
}

/// Test double for [`KeyedSource`] whose iterator yields entries in descending
/// key order, intentionally violating the trait's ordering contract.
///
/// Entry `i` is exposed under key `ShipId(i)`. The reversed order exercises
/// order-sensitive equality checks.
///
/// # Panics
///
/// Iterating the iterator returned by [`KeyedSource::iter`] panics when `N` is
/// greater than 256, because indices above `u8::MAX` cannot be represented by
/// [`ShipId`].
#[derive(Debug)]
pub struct ReversedSource<T, const N: usize> {
    entries: [Option<T>; N],
}

impl<T, const N: usize> ReversedSource<T, N> {
    /// Builds a source whose entry `i` is keyed by `ShipId(i)`.
    pub fn new(entries: [Option<T>; N]) -> Self {
        Self { entries }
    }
}

impl<T: Debug + Send, const N: usize> KeyedSource for ReversedSource<T, N> {
    type Key = ShipId;
    type Value = Option<T>;

    /// Iterates over all entries in descending [`ShipId`] order.
    ///
    /// # Panics
    ///
    /// Panics when consumed if `N > 256`, because an index above `255` cannot
    /// be converted to a [`ShipId`].
    fn iter(&self) -> Box<dyn Iterator<Item = (ShipId, &Option<T>)> + '_> {
        Box::new(
            self.entries
                .iter()
                .enumerate()
                .rev() // Here we reverse iter
                .map(|(index, value)| {
                    let id = u8::try_from(index).expect("test source has at most 256 entries");
                    (ShipId(id), value)
                }),
        )
    }

    /// Returns the entry stored at `key`.
    ///
    /// # Panics
    ///
    /// Panics if `key.index() >= N`.
    fn get(&self, key: ShipId) -> &Option<T> {
        &self.entries[key.index()]
    }
}
