use std::collections::BTreeMap;

use geometry::Map;
use shared::ShipId;

use crate::channels::channel_types::{AdmiraltyToCartographerChannel, AdmiraltyToShipChannel};
use crate::messages::message_types::{
    AdmiraltyToCartographer, AdmiraltyToShip, CartographerToAdmiralty, ShipToAdmiralty,
};

pub use crate::channels::channel_management::CapacityManager;
pub use crate::channels::channel_management::DeadlineManager;
pub use crate::messages::communication_utils::CommsOutcome;

/// Trait that the messaging system of the Admiralty has to implement in order to manage messages from/to the Ships and the Cartographer.
pub trait AdmiraltyMessageManager<T: Map + Clone + PartialEq + Send> {
    /// Sends a message to all ships.
    ///
    /// Intended to be used for system messages like `Welcome` and `GameOver`
    fn broadcast_to_ship(&mut self, message: AdmiraltyToShip<T>);
    /// Sends a message to a specific ship.
    fn send_to_ship(&mut self, ship_id: ShipId, message: AdmiraltyToShip<T>) -> CommsOutcome<AdmiraltyToShip<T>>;
    /// Receives a message from a specific ship.
    fn receive_from_ship(&mut self, ship_id: ShipId) -> CommsOutcome<ShipToAdmiralty>;
    /// Sends a message to the cartographer.
    fn send_to_cartographer(&mut self, message: AdmiraltyToCartographer) -> CommsOutcome<AdmiraltyToCartographer>;
    /// Receives a message from the cartographer.
    fn receive_from_cartographer(&mut self) -> CommsOutcome<CartographerToAdmiralty>;
}

/// Struct that manages the channels used by the Admiralty to communicate with the Ships and the Cartographer.
///
/// Stores :
/// - A BTreeMap that maps a ShipId to its respective channels that allow the Admiralty to communicate with that Ship.
/// - A channel that allows the Admiralty to communicate with the Cartographer.
/// - The maximum time (in milliseconds) allowed for a ship to respond to a message from the Admiralty.
/// - The maximum capacity of the channels used for communication between the Admiralty and the Ships or the Cartographer.
pub struct AdmiraltyChannelManager<T: Map + Clone + PartialEq + Send> {
    /// A BTreeMap that maps a ShipId to its respective channels that allow the Admiralty to communicate with that Ship.
    pub(super) ship_channels: BTreeMap<ShipId, AdmiraltyToShipChannel<T>>,

    /// A channel that allows the Admiralty to communicate with the Cartographer.
    pub(super) cartographer_channel: AdmiraltyToCartographerChannel,

    /// Maximum time (_milliseconds_) allowed for a ship to respond to a message from the Admiralty.
    pub(super) response_deadline: u64,

    /// Maximum capacity of the channels used for communication between the Admiralty and the Ships or the Cartographer.
    pub(super) channel_capacity: usize,
}
