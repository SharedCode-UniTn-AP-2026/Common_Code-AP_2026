use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use geometry::Map;
use shared::{Round, ShipId};

use crate::channels::channel_types::{AdmiraltyToCartographerChannel, AdmiraltyToShipChannel};
use crate::messages::message_types::{
    AdmiraltyToCartographer, AdmiraltyToShip, CartographerToAdmiralty, ShipToAdmiralty,
};

pub use crate::channels::channel_management::CapacityManager;
pub use crate::messages::communication_utils::CommsOutcome;

/// Trait that the messaging system of the Admiralty has to implement in order to manage messages from/to the Ships and the Cartographer.
pub trait AdmiraltyMessageManager<T: Map + Clone + PartialEq + Send> {
    /// Sends a message to all ships.
    ///
    /// If a ship results "disconnected" it gets removed from the BTreeMap of memorized (ShipId, AdmiraltyToShipChannel).
    ///
    /// Intended to be used for system messages like `Welcome` and `GameOver`
    ///
    /// Returns
    /// - `CommsOutcome::Success(None)` : Message sent
    /// - `CommsOutcome::NonExistent` : Message could not be sent because the message type is not clonable and could not be sent to all ships (_Allowed messages: `Welcome`, `GameOver`_)
    fn broadcast_to_ship(&mut self, message: AdmiraltyToShip<T>) -> CommsOutcome<T>;
    /// Sends a message to a ship.
    ///
    /// If a ship results "disconnected" it gets removed from the BTreeMap of memorized (ShipId, AdmiraltyToShipChannel).
    ///
    /// # Returns
    /// - `CommsOutcome::Success(None)` : Message sent
    /// - `CommsOutcome::Full` : Message could not be sent because the channel is full
    /// - `CommsOutcome::NonExistent` : Message could not be sent because either the ShipId has never existed or the corresponding ship has been disconnected
    fn send_to_ship(&mut self, ship_id: ShipId, message: AdmiraltyToShip<T>) -> CommsOutcome<AdmiraltyToShip<T>>;
    /// Recieves the submission of a ship for its open round.
    ///
    /// If a ship results "disconnected" it gets removed from the `BTreeMap` of memorized (`ShipId`, `AdmiraltyToShipChannel`).
    ///
    /// # Returns
    /// - `CommsOutcome::Success(message)` : First submission for the open round. One already queued when the deadline passes is still accepted
    /// - `CommsOutcome::TimeOut` : The deadline has passed, or no round is open for this ship
    /// - `CommsOutcome::NonExistent` : Message could not be recieved because either the `ShipId` has never existed or the corresponding ship has been disconnected.
    fn receive_from_ship(&mut self, ship_id: ShipId) -> CommsOutcome<ShipToAdmiralty>;

    /// Sends a message to the cartographer.
    ///
    /// # Returns
    /// - `CommsOutcome::Success(None)` : Message sent
    /// - `CommsOutcome::Full` : Message could not be sent because the channel is full
    /// - `CommsOutcome::NonExistent` : The cartographer has disconnected
    fn send_to_cartographer(&mut self, message: AdmiraltyToCartographer) -> CommsOutcome<AdmiraltyToCartographer>;

    /// Returns the next queued message from the cartographer waiting for a maximum of 50ms.
    ///
    /// Intended to be called while the game is running.
    ///
    /// # Returns
    /// - `CommsOutcome::Success(Some(message))` : Message recieved
    /// - `CommsOutcome::TimeOut` : No message is queued
    /// - `CommsOutcome::NonExistent` : The cartographer has disconnected
    fn try_receive_from_cartographer(&mut self) -> CommsOutcome<CartographerToAdmiralty>;
    /// Blocks until the cartographer sends a message.
    ///
    /// Intended to be called while the game is paused.
    ///
    /// Periodically prints a message if the cartographer does not respond within 500ms, to indicate that it might be hanging.
    ///
    /// # Returns
    /// - `CommsOutcome::Success(Some(message))` : Message recieved
    /// - `CommsOutcome::NonExistent` : The cartographer has disconnected, so the game should resume
    fn wait_receive_from_cartographer(&mut self) -> CommsOutcome<CartographerToAdmiralty>;
}

/// Struct that manages the channels used by the Admiralty to communicate with the Ships and the Cartographer.
///
/// Stores :
/// - A BTreeMap that maps a ShipId to its respective channels that allow the Admiralty to communicate with that Ship.
/// - A channel that allows the Admiralty to communicate with the Cartographer.
/// - The round currently open for each Ship and its deadline.
/// - The maximum capacity of the channels used for communication between the Admiralty and the Ships or the Cartographer.
pub struct AdmiraltyChannelManager<T: Map + Clone + PartialEq + Send> {
    /// A BTreeMap that maps a ShipId to its respective channels that allow the Admiralty to communicate with that Ship.
    pub(super) ship_channels: BTreeMap<ShipId, AdmiraltyToShipChannel<T>>,

    /// A channel that allows the Admiralty to communicate with the Cartographer.
    /// `None` once the Cartographer has disconnected.
    pub(super) cartographer_channel: Option<AdmiraltyToCartographerChannel>,

    /// The round opened by the last `RoundOpen` sent to each Ship, until its submission is received.
    pub(super) open_rounds: BTreeMap<ShipId, OpenRound>,

    /// Maximum capacity of the channels used for communication between the Admiralty and the Ships or the Cartographer.
    pub(super) channel_capacity: usize,
}

/// A round opened for a Ship and the moment its submission stops being accepted.
#[derive(Clone, Copy)]
pub(super) struct OpenRound {
    pub(super) round: Round,
    pub(super) deadline: Instant,
}

impl OpenRound {
    /// Starts the deadline of `message` if it is a `RoundOpen`.
    pub(super) fn starting_now<T: Map + Clone + PartialEq + Send>(message: &AdmiraltyToShip<T>) -> Option<Self> {
        match message {
            AdmiraltyToShip::RoundOpen { round, deadline_ms, .. } => Some(OpenRound {
                round: *round,
                deadline: Instant::now() + Duration::from_millis(u64::from(*deadline_ms)),
            }),
            _ => None,
        }
    }
}
