//! This module contains helper functions to help manage messages and channels

use std::collections::BTreeMap;

use geometry::Map;
use shared::ShipId;

use crate::api::admiralty::AdmiraltyChannelManager;
use crate::channels::channel_generation::*;
use crate::channels::channel_management::*;

impl<T: Map + Clone + PartialEq + Send> AdmiraltyChannelManager<T> {
    /// Creates a new instance of AdmiraltyChannelManager.
    pub fn new(channel_generator: &mut ChannelGenerator<T>) -> Self {
        let admiralty_enpoints = channel_generator.get_admiralty_endpoints();

        AdmiraltyChannelManager {
            ship_channels: admiralty_enpoints.ships,
            cartographer_channel: Some(admiralty_enpoints.cartographer),
            open_rounds: BTreeMap::new(),
            channel_capacity: channel_generator.channel_capacity,
        }
    }

    /// Removes a ship from the BTreeMap of memorized (ShipId, AdmiraltyToShipChannel).
    pub fn remove_ship(&mut self, ship_id: ShipId) {
        self.ship_channels.remove(&ship_id);
        self.open_rounds.remove(&ship_id);
    }
}

impl<T: Map + Clone + PartialEq + Send> CapacityManager for AdmiraltyChannelManager<T> {
    fn get_channel_capacity(&self) -> usize {
        self.channel_capacity
    }
}
