use geometry::Map;

use crate::{channels::channel_generation::*, channels::channel_management::CapacityManager};

use super::CartographerChannelManager;

impl CartographerChannelManager {
    pub fn new<T: Map + Clone + PartialEq + Send>(channel_generator: &mut ChannelGenerator<T>) -> Self {
        Self {
            admiralty_channel: channel_generator.get_cartographer_endpoint(),
            channel_capacity: channel_generator.channel_capacity.clone(),
        }
    }
}

impl CapacityManager for CartographerChannelManager {
    fn get_channel_capacity(&self) -> usize {
        self.channel_capacity
    }
}
