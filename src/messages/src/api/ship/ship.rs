use geometry::Map;

use crate::channels::channel_types::ShipToAdmiraltyChannel;
use crate::messages::message_types::{AdmiraltyToShip, ShipToAdmiralty};

pub use crate::channels::channel_management::CapacityManager;
pub use crate::messages::communication_utils::CommsOutcome;

/// # Ship channel manager
///
/// Manages the Ship's communication channel with the Admiralty.
///
/// Stores:
/// - A channel that allows the Ship to communicate with the Admiralty.
/// - The maximum capacity of the channels used for communication with the Admiralty.
pub struct ShipChannelManager<T: Map + Clone + PartialEq + Send> {
    /// Channel used by the Ship to communicate with the Admiralty.
    pub(super) admiralty_channel: ShipToAdmiraltyChannel<T>,

    /// Maximum number of messages that each communication channel can buffer.
    pub(super) channel_capacity: usize,
}

/// Defines the Ship side of the messaging protocol.
///
/// Implementations submit actions to the Admiralty and receive protocol messages.
#[allow(unused)]
pub trait ShipMessageManager<T: Map + Clone + PartialEq + Send> {
    /// Waits for the welcome message from the Admiralty.
    // fn wait_welcome(&self) -> Welcome;

    /// Sends a submission or other outbound message to the Admiralty.
    ///
    /// This is normally used to submit the Ship's action and outgoing letters.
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
    fn send_to_admiralty(&self, message: ShipToAdmiralty) -> CommsOutcome<ShipToAdmiralty>;

    /// Waits for the `RoundOpen` message from the Admiralty.
    ///
    /// The Ship can then select an action and submit it.
    // fn round_open(&self) -> RoundOpen;

    /// Blocks until a message from the Admiralty arrives.
    ///
    /// Returns `CommsOutcome::NonExistent` once the Admiralty has dropped its endpoint and the
    /// channel is empty, so a Ship that has received `GameOver` can return instead of waiting.
    ///
    /// # Returns
    ///
    /// * `CommsOutcome::Success(Some(message))` when an Admiralty message was received.
    /// * `CommsOutcome::NonExistent` when the Admiralty endpoint is disconnected.
    fn receive_from_admiralty(&self) -> CommsOutcome<AdmiraltyToShip<T>>;
}
