use geometry::Map;
use shared::ShipId;

use crate::{
    api::ship::ShipChannelManager,
    channels::channel_generation::{ChannelGenerationInterface, ChannelGenerator},
};

pub use crate::channels::channel_management::CapacityManager;

impl<T: Map + Clone + PartialEq + Send> ShipChannelManager<T> {
    /// # Creates a Ship channel manager
    ///
    /// Takes the endpoint for `shipid` from `channel_generator` and stores its
    /// configured channel capacity.
    ///
    /// # Arguments
    ///
    /// * `channel_generator` - Generator holding the communication endpoints.
    /// * `shipid` - Identifier of the Ship whose endpoint is requested.
    ///
    /// # Returns
    ///
    /// A manager containing the endpoint assigned to `shipid`.
    ///
    /// # Panics
    ///
    /// Panics if `shipid` is unknown or its endpoint has already been assigned.
    pub fn new(channel_generator: &mut ChannelGenerator<T>, shipid: ShipId) -> Self {
        Self {
            admiralty_channel: channel_generator.get_ship_endpoint(shipid),
            channel_capacity: channel_generator.channel_capacity,
        }
    }
}

impl<T: Map + Clone + PartialEq + Send> CapacityManager for ShipChannelManager<T> {
    fn get_channel_capacity(&self) -> usize {
        self.channel_capacity
    }
}
