#![allow(dead_code)]

use ap_2026_common_code_views::{EntityId, KeyedSource};
use shared::ShipId;
use std::collections::BTreeMap;
use std::fmt::Debug;

// Static asserts functions
// N.B: The first 4 functions were suggested by an AI and were deemed a better solution that the original one (runtime check), 
// as they solve the problem at compilation
pub fn assert_debug<T: std::fmt::Debug>() {}
pub fn assert_copy<T: Copy>() {}
pub fn assert_clone<T: Clone>() {}
pub fn assert_eq_trait<T: Eq>() {}
pub fn assert_send<T: Send>() {}

// Testing an Array implementation of KeyedSource
#[derive(Debug)]
pub struct ArraySource<T, const N: usize> {
    entries: [Option<T>; N],
}

impl<T, const N: usize> ArraySource<T, N> {
    pub fn new(entries: [Option<T>; N]) -> Self {
        Self { entries }
    }
}

impl<T: Debug + Send, const N: usize> KeyedSource for ArraySource<T, N> {
    type Key = ShipId;
    type Value = Option<T>;

    fn iter(&self) -> Box<dyn Iterator<Item = (ShipId, &Option<T>)> + '_> {
        Box::new(
            self.entries
                .iter()
                .enumerate()
                .map(|(index, value)| {
                    // Here we use u8 because the official implementation of ShipId is u8.
                    let id = u8::try_from(index).expect("test source has at most 256 entries");
                    (ShipId(id), value)
                }),
        )
    }

    fn get(&self, key: ShipId) -> &Option<T> {
        &self.entries[key.index()]
    }
}

// Testing a BTreeMap implementation of KeyedSource
#[derive(Debug)]
pub struct MapSource<T> {
    entries: BTreeMap<ShipId, Option<T>>,
}

impl<T> MapSource<T> {
    pub fn new(entries: impl IntoIterator<Item = (ShipId, Option<T>)>) -> Self {
        Self {
            entries: entries.into_iter().collect(),
        }
    }
}

impl<T: Debug + Send> KeyedSource for MapSource<T> {
    type Key = ShipId;
    type Value = Option<T>;

    fn iter(&self) -> Box<dyn Iterator<Item = (ShipId, &Option<T>)> + '_> {
        Box::new(self.entries.iter().map(|(key, value)| (*key, value)))
    }

    // Panics when get fails
    fn get(&self, key: ShipId) -> &Option<T> {
        self.entries
            .get(&key)
            .expect("failed to get requested key")
    }
}

// Array implementation, but the iterator is reversed (wrong order)
#[derive(Debug)]
pub struct ReversedSource<T, const N: usize> {
    entries: [Option<T>; N],
}

impl<T, const N: usize> ReversedSource<T, N> {
    pub fn new(entries: [Option<T>; N]) -> Self {
        Self { entries }
    }
}

impl<T: Debug + Send, const N: usize> KeyedSource for ReversedSource<T, N> {
    type Key = ShipId;
    type Value = Option<T>;

    fn iter(&self) -> Box<dyn Iterator<Item = (ShipId, &Option<T>)> + '_> {
        Box::new(
            self.entries
                .iter()
                .enumerate()
                .rev()// Here we reverse iter
                .map(|(index, value)| {
                    let id = u8::try_from(index).expect("test source has at most 256 entries");
                    (ShipId(id), value)
                }),
        )
    }

    fn get(&self, key: ShipId) -> &Option<T> {
        &self.entries[key.index()]
    }
}