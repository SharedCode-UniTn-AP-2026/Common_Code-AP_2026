//! Provides the ship trait and its interface for ship controllers.

use geometry::Map;
use messages::harness_prelude::ShipChannelManager;

/// Defines the behavior required by a ship controller.
pub trait ShipTrait<T: Map + Clone + PartialEq + Send> {
    /// Creates a new ship controller.
    fn new(channels: ShipChannelManager<T>) -> Self;

    /// Starts the ship controller's execution.
    fn run(&mut self);
}
