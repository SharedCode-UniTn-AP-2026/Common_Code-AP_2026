use crate::channels::channel_types::CartographerToAdmiraltyChannel;
use crate::messages::message_types::{AdmiraltyToCartographer, CartographerToAdmiralty};

pub use crate::channels::channel_management::CapacityManager;
pub use crate::messages::communication_utils::CommsOutcome;

#[allow(unused)]
pub struct CartographerChannelManager {
    /// A channel that allows the Admiralty to communicate with the Cartographer.
    pub(super) admiralty_channel: CartographerToAdmiraltyChannel,

    /// Maximum capacity of the channels used for communication between the Admiralty and the Ships or the Cartographer.
    pub(super) channel_capacity: usize,
}

/// Trait that defines helper functions for entities that have to manage messages from/to the Cartographer
#[allow(unused)]
pub trait CartographerMessageManager {
    fn send_to_admiralty(&self, message: CartographerToAdmiralty) -> CommsOutcome<CartographerToAdmiralty>;

    fn receive_from_admiralty(&self) -> CommsOutcome<AdmiraltyToCartographer>;
}
