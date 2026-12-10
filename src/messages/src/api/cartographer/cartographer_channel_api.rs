use geometry::Map;

use crate::{
    channels::channel_generation::{ChannelGenerationInterface, ChannelGenerator},
    channels::channel_management::CapacityManager,
};

use super::CartographerChannelManager;

impl CartographerChannelManager {
    /// # Creates a Cartographer channel manager
    ///
    /// Takes the Cartographer endpoint from `channel_generator` and stores
    /// its configured channel capacity.
    ///
    /// # Arguments
    ///
    /// * `channel_generator` - Generator holding the communication endpoints.
    ///
    /// # Returns
    ///
    /// A manager containing the assigned Cartographer endpoint.
    ///
    /// # Panics
    ///
    /// Panics if the Cartographer endpoint has already been assigned.
    pub fn new<T: Map + Clone + PartialEq + Send>(channel_generator: &mut ChannelGenerator<T>) -> Self {
        Self {
            admiralty_channel: channel_generator.get_cartographer_endpoint(),
            channel_capacity: channel_generator.channel_capacity,
        }
    }
}

impl CapacityManager for CartographerChannelManager {
    fn get_channel_capacity(&self) -> usize {
        self.channel_capacity
    }
}
