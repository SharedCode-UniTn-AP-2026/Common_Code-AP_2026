use geometry::Map;

use crate::channels::channel_types::ShipToAdmiraltyChannel;
use crate::messages::message_types::{AdmiraltyToShip, ShipToAdmiralty};

pub use crate::channels::channel_management::CapacityManager;
pub use crate::messages::communication_utils::CommsOutcome;

pub struct ShipChannelManager<T: Map + Clone + PartialEq + Send> {
    /// A channel that allows the Admiralty to communicate with the Cartographer.
    pub(super) admiralty_channel: ShipToAdmiraltyChannel<T>,

    /// Maximum capacity of the channels used for communication between the Admiralty and the Ships or the Cartographer.
    pub(super) channel_capacity: usize,
}

/// Trait that defines helper functions for entities that have to manage messages from/to the Ships.
#[allow(unused)]
pub trait ShipMessageManager<T: Map + Clone + PartialEq + Send> {
    /// Wait welcome message received by Admiralty
    // fn wait_welcome(&self) -> Welcome;

    /// Sends a message to the Admiralty.
    ///
    /// Intended to be used for select the action the ship want to do
    fn send_to_admiralty(&self, message: ShipToAdmiralty) -> CommsOutcome<ShipToAdmiralty>;

    /// Wait RoundOpen message received by Admiralty
    ///
    /// The ship then can select the action and call submit
    // fn round_open(&self) -> RoundOpen;

    /// Blocks until a message from the Admiralty arrives.
    ///
    /// Returns `CommsOutcome::NonExistent` once the Admiralty has dropped its endpoint and the
    /// channel is empty, so a Ship that has received `GameOver` can return instead of waiting.
    fn receive_from_admiralty(&self) -> CommsOutcome<AdmiraltyToShip<T>>;
}
