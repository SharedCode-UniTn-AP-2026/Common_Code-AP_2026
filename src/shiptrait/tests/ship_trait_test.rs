use geometry::{DefaultMap, Map};
use messages::harness_prelude::ShipChannelManager;

use ap_2026_common_code_shiptrait::ship_trait::ShipTrait;

/// Minimal implementation used to verify the `ShipTrait` contract.
struct TestShip<T: Map + Clone + PartialEq + Send> {
    _marker: std::marker::PhantomData<T>,
}

impl<T: Map + Clone + PartialEq + Send> ShipTrait<T> for TestShip<T> {
    fn new(_channels: ShipChannelManager<T>) -> Self {
        Self {
            _marker: std::marker::PhantomData,
        }
    }

    fn run(&mut self) {}
}

/// Verifies that a concrete Ship type can implement `ShipTrait`.
#[test]
fn test_ship_trait_implementation() {
    fn assert_ship_trait<T, S>()
    where
        T: Map + Clone + PartialEq + Send,
        S: ShipTrait<T>,
    {
    }

    assert_ship_trait::<DefaultMap, TestShip<DefaultMap>>();
}
