//! This module contains helper functions to help manage messages and channels

use std::collections::BTreeMap;

use geometry::Map;
use shared::ShipId;

use crate::api::admiralty::AdmiraltyChannelManager;
use crate::channels::channel_generation::{ChannelGenerationInterface, ChannelGenerator};
use crate::channels::channel_management::CapacityManager;

impl<T: Map + Clone + PartialEq + Send> AdmiraltyChannelManager<T> {
    /// Creates an Admiralty channel manager and takes the Admiralty endpoints from the generator.
    ///
    /// # Arguments
    ///
    /// * `channel_generator` - Generator that owns the communication endpoints.
    ///
    /// # Returns
    ///
    /// A channel manager configured with the generated Ship and Cartographer endpoints.
    ///
    /// # Panics
    ///
    /// Panics if the Admiralty endpoints have already been taken from `channel_generator`.
    pub fn new(channel_generator: &mut ChannelGenerator<T>) -> Self {
        let admiralty_enpoints = channel_generator.get_admiralty_endpoints();

        AdmiraltyChannelManager {
            ship_channels: admiralty_enpoints.ships,
            cartographer_channel: Some(admiralty_enpoints.cartographer),
            open_rounds: BTreeMap::new(),
            channel_capacity: channel_generator.channel_capacity,
        }
    }

    /// Removes a Ship and its open-round state from the channel manager.
    ///
    /// Removing an unknown Ship identifier has no effect.
    ///
    /// # Arguments
    ///
    /// * `ship_id` - Identifier of the Ship to remove.
    ///
    /// # Returns
    ///
    /// This method does not return a value.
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
