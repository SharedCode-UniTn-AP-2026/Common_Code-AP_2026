use crate::channels::channel_types::CartographerToAdmiraltyChannel;
use crate::messages::message_types::{AdmiraltyToCartographer, CartographerToAdmiralty};

pub use crate::channels::channel_management::CapacityManager;
pub use crate::messages::communication_utils::CommsOutcome;

/// # Cartographer channel manager
///
/// Manages the Cartographer's communication channel with the Admiralty.
///
/// Stores:
/// - A channel that allows the Cartographer to communicate with the Admiralty.
/// - The maximum capacity of the channel used for communication with the Admiralty.
#[allow(unused)]
pub struct CartographerChannelManager {
    /// Channel used by the Cartographer to communicate with the Admiralty.
    pub(super) admiralty_channel: CartographerToAdmiraltyChannel,

    /// Maximum number of messages that each communication channel can buffer.
    pub(super) channel_capacity: usize,
}

/// Defines the Cartographer side of the messaging protocol.
///
/// Implementations exchange control messages and state reports with the Admiralty.
#[allow(unused)]
pub trait CartographerMessageManager {
    /// Sends a message to the Admiralty.
    ///
    /// # Arguments
    ///
    /// * `message` - Message to send.
    ///
    /// # Returns
    ///
    /// * `CommsOutcome::Success(None)` when the message was sent.
    /// * `CommsOutcome::Full` when the channel has no available buffer slot.
    /// * `CommsOutcome::NonExistent` when the Admiralty has disconnected.
    fn send_to_admiralty(&self, message: CartographerToAdmiralty) -> CommsOutcome<CartographerToAdmiralty>;

    /// Attempts to receive the next queued Admiralty message, waiting at most 50 ms.
    ///
    /// This can be used to check for Admiralty messages while the game is running.
    ///
    /// # Returns
    ///
    /// * `CommsOutcome::Success(Some(message))` when a message was received.
    /// * `CommsOutcome::TimeOut` when no message arrived within 50 ms.
    /// * `CommsOutcome::NonExistent` when the Admiralty has disconnected.
    fn try_receive_from_admiralty(&self) -> CommsOutcome<AdmiraltyToCartographer>;

    /// Blocks until the Admiralty sends a message or disconnects.
    ///
    /// Intended to be called when waiting for the next state.
    ///
    /// If no message arrives within 500 ms, the implementation prints a warning and
    /// continues waiting.
    ///
    /// # Returns
    ///
    /// * `CommsOutcome::Success(Some(message))` when a message was received.
    /// * `CommsOutcome::NonExistent` when the Admiralty disconnected.
    fn wait_receive_from_admiralty(&self) -> CommsOutcome<AdmiraltyToCartographer>;
}
