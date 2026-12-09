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
    /// Sends a message to the Admiralty.
    ///
    /// # Returns
    /// - `CommsOutcome::Success(None)` : Message sent
    /// - `CommsOutcome::Full` : Message could not be sent because the channel is full
    /// - `CommsOutcome::NonExistent` : Message could not be sent because admiralty has disconnected
    fn send_to_admiralty(&self, message: CartographerToAdmiralty) -> CommsOutcome<CartographerToAdmiralty>;

    /// Returns the next queued message from the admiralty waiting for a maximum of 50ms.
    ///
    /// Could be used to check if the admiralty has sent a message while the game is running.
    ///
    /// # Returns
    /// - `CommsOutcome::Success(Some(message))` : Message recieved
    /// - `CommsOutcome::TimeOut` : No message is queued
    /// - `CommsOutcome::NonExistent` : The admiralty has disconnected
    fn try_receive_from_admiralty(&self) -> CommsOutcome<AdmiraltyToCartographer>;

    /// Blocks until the admiralty sends a message.
    ///
    /// Intended to be called when waiting for the next state.
    ///
    /// Periodically prints a message if the admiralty does not respond within 500ms, to indicate that it might be hanging.
    ///
    /// # Returns
    /// - `CommsOutcome::Success(Some(message))` : Message recieved
    /// - `CommsOutcome::NonExistent` : The admiralty has disconnected, so the game should resume
    fn wait_receive_from_admiralty(&self) -> CommsOutcome<AdmiraltyToCartographer>;
}
