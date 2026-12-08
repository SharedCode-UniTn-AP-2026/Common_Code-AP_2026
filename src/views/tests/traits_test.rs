//! Integration tests for [`EntityId`] and [`ShipPosition`].
mod common;

use crate::common::assert_copy;
use ap_2026_common_code_views::{EntityId, ShipPosition};
use shared::{IslandId, ShipId};

#[test]
fn ship_id_roundtrip_across_all_u8_indices() {
    // `EntityId` requires `from_index` and `index` to be exact inverses
    // across the entire `0..=255` range supported by `u8`.
    for i in 0..=usize::from(u8::MAX) {
        let id = ShipId::from_index(i);
        assert_eq!(id.index(), i);
    }
}

#[test]
fn island_id_roundtrip_across_all_u8_indices() {
    // Same round-trip contract verified for `IslandId`.
    for i in 0..=usize::from(u8::MAX) {
        let id = IslandId::from_index(i);
        assert_eq!(id.index(), i);
    }
}

#[test]
fn entity_id_truncates_indices_above_u8_max_without_panicking() {
    // Documented overflow behavior in `traits.rs`: `idx as u8` wraps modulo 256
    // rather than panicking when `idx > u8::MAX as usize`.
    assert_eq!(ShipId::from_index(256), ShipId(0));
    assert_eq!(ShipId::from_index(257), ShipId(1));
    assert_eq!(ShipId::from_index(511), ShipId(255));

    assert_eq!(IslandId::from_index(256), IslandId(0));
    assert_eq!(IslandId::from_index(258), IslandId(2));
    assert_eq!(IslandId::from_index(511), IslandId(255));
}

#[test]
fn entity_id_preserves_copy_and_equality_semantics() {
    // `EntityId: Copy` ensures IDs can be passed by value into `KeyedSource::get`
    // without moving ownership.
    let ship = ShipId::from_index(7);
    let ship_copy = ship;
    assert_eq!(ship.index(), ship_copy.index());
    assert_copy::<ShipId>();

    let island = IslandId::from_index(3);
    let island_copy = island;
    assert_eq!(island.index(), island_copy.index());
    assert_copy::<IslandId>();
}
