use geometry::Map;

use crate::api::ship::ChannelManager;
use crate::channels::channel_generation::*;

use super::CartographerChannelManager;

impl CartographerChannelManager {
    pub fn new<T: Map + Clone + PartialEq + Eq>(channel_generator: &mut ChannelGenerator<T>) -> Self {
        Self {
            admiralty_channel: channel_generator.get_cartographer_endpoint(),
            channel_capacity: channel_generator.channel_capacity.clone(),
        }
    }
}

impl ChannelManager for CartographerChannelManager {
    fn get_response_deadline(&self) -> u64 {
        println!(
            "Cartographer has no deadline on communication. To relay deadline to ships send a CartographerToAdmiralty message with the deadline to the Admiralty."
        );
        0
    }

    fn get_channel_capacity(&self) -> usize {
        self.channel_capacity
    }

    fn set_response_deadline(&mut self, _response_deadline: u64) {
        println!(
            "Cartographer has no deadline on communication. To relay deadline to ships send a CartographerToAdmiralty message with the deadline to the Admiralty."
        );
    }
}
