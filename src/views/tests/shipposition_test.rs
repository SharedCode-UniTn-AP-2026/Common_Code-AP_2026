mod common;

use crate::common::ArraySource;
use ap_2026_common_code_views::ShipPosition;
use geometry::Cell;
use shared::ShipId;

// In this test we just check if ShipPosition correctly returns its values
#[test]
fn ship_position_alias_maps_ship_ids_to_optional_values() {
    let source: Box<ShipPosition<Cell>> = Box::new(ArraySource::new([
        Some(Cell { q: 0, r: 0 }),
        None,
        Some(Cell { q: 2, r: -1 }),
    ]));

    assert_eq!(source.get(ShipId(0)), &Some(Cell { q: 0, r: 0 }));
    assert_eq!(source.get(ShipId(1)), &None);
    assert_eq!(source.get(ShipId(2)), &Some(Cell { q: 2, r: -1 }));

    let collected: Vec<_> = source.iter().map(|(id, cell)| (id, *cell)).collect();
    assert_eq!(
        collected,
        vec![
            (ShipId(0), Some(Cell { q: 0, r: 0 })),
            (ShipId(1), None),
            (ShipId(2), Some(Cell { q: 2, r: -1 })),
        ]
    );
}
