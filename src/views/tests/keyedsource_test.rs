mod common;

use ap_2026_common_code_views::{KeyedSource, ShipPosition, ShipView};
use common::*;
use geometry::Cell;
use shared::ShipId;


#[test]
fn keyed_source_iter_returns_entries_in_ascending_key_order() {
    let source = ArraySource::new([Some(10), None, Some(30)]);
    let collected: Vec<_> = source.iter().map(|(key, value)| (key, *value)).collect();

    assert_eq!(
        collected,
        vec![
            (ShipId(0), Some(10)),
            (ShipId(1), None),
            (ShipId(2), Some(30)),
        ]
    );
    assert!(source.iter().eq(source.iter()));
}

#[test]
fn keyed_source_get_returns_all_values() {
    let source = ArraySource::new([Some(10), None, Some(30)]);

    assert_eq!(source.get(ShipId(0)), &Some(10));
    assert_eq!(source.get(ShipId(1)), &None);
    assert_eq!(source.get(ShipId(2)), &Some(30));
}

// We test if comparison actually compares content and not the types
#[test]
fn dyn_keyed_source_equality_compares_contents_not_concrete_types() {
    let array: Box<ShipPosition<i32>> = Box::new(ArraySource::new([Some(1), Some(2)]));
    let map: Box<ShipPosition<i32>> = Box::new(MapSource::<i32>::new([
        (ShipId(0), Some(1)),
        (ShipId(1), Some(2)),
    ]));

    assert_eq!(*array, *map);
}

#[test]
fn dyn_keyed_source_equality_is_order_sensitive() {
    let ascending: Box<ShipPosition<i32>> = Box::new(ArraySource::new([Some(1), Some(2)]));
    let descending: Box<ShipPosition<i32>> = Box::new(ReversedSource::new([Some(1), Some(2)]));

    assert_ne!(*ascending, *descending);
}

#[test]
fn dyn_keyed_source_equality_checks_keys_values_and_length() {
    let base: Box<ShipPosition<i32>> = Box::new(ArraySource::new([Some(1), Some(2)]));
    let different_value: Box<ShipPosition<i32>> = Box::new(ArraySource::new([Some(1), Some(3)]));
    let different_key: Box<ShipPosition<i32>> = Box::new(MapSource::<i32>::new([
        (ShipId(1), Some(1)),
        (ShipId(2), Some(2)),
    ]));
    let shorter: Box<ShipPosition<i32>> = Box::new(ArraySource::new([Some(1)]));

    assert_ne!(*base, *different_value);
    assert_ne!(*base, *different_key);
    assert_ne!(*base, *shorter);
}

#[test]
fn dyn_keyed_source_empty_sources_are_equal() {
    let array: Box<ShipPosition<i32>> = Box::new(ArraySource::<i32, 0>::new([]));
    let map: Box<ShipPosition<i32>> = Box::new(MapSource::<i32>::new([]));

    assert_eq!(*array, *map);
}

#[test]
fn keyed_source_trait_objects_are_send_and_debug() {
    assert_send::<Box<ShipPosition<Cell>>>();
    assert_send::<Box<ShipPosition<ShipView>>>();
    assert_debug::<Box<ShipPosition<Cell>>>();
    assert_debug::<Box<ShipPosition<ShipView>>>();
}