use geometry::Map;
use shared::ShipId;

use crate::{api::ship::ShipChannelManager, channels::channel_generation::*};

pub use crate::channels::channel_management::CapacityManager;

impl<T: Map + Clone + PartialEq + Send> ShipChannelManager<T> {
    pub fn new(channel_generator: &mut ChannelGenerator<T>, shipid: ShipId) -> Self {
        Self {
            admiralty_channel: channel_generator.get_ship_endpoint(shipid),
            channel_capacity: channel_generator.channel_capacity.clone(),
        }
    }
}

impl<T: Map + Clone + PartialEq + Send> CapacityManager for ShipChannelManager<T> {
    fn get_channel_capacity(&self) -> usize {
        self.channel_capacity
    }
}
