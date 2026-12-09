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

/// Defines the Admiralty side of the messaging protocol.
///
/// Implementations manage direct Ship communication, submissions for open rounds,
/// and communication with the Cartographer.
pub trait AdmiraltyMessageManager<T: Map + Clone + PartialEq + Send> {
    /// Sends a message to all known Ships.
    ///
    /// A disconnected Ship is removed from the Admiralty's channel map.
    ///
    /// This is intended for protocol-wide messages such as `Welcome` and `GameOver`.
    /// The Admiralty rejects a broadcast if the message cannot be cloned for all Ships.
    ///
    /// # Arguments
    ///
    /// * `message` - The message to broadcast to every known Ship.
    ///
    /// # Returns
    ///
    /// * `CommsOutcome::Success(None)` when the broadcast completed.
    /// * `CommsOutcome::NonExistent` when the message is not clonable or cannot be
    ///   delivered to all Ships.
    fn broadcast_to_ship(&mut self, message: AdmiraltyToShip<T>) -> CommsOutcome<T>;

    /// Sends a message to one Ship.
    ///
    /// Sending `RoundOpen` also starts that Ship's submission deadline. A disconnected
    /// Ship is removed from the Admiralty's channel map.
    ///
    /// # Arguments
    ///
    /// * `ship_id` - Identifier of the destination Ship.
    /// * `message` - Message to send.
    ///
    /// # Returns
    ///
    /// * `CommsOutcome::Success(None)` when the message was sent.
    /// * `CommsOutcome::Full` when the destination channel has no available buffer slot.
    /// * `CommsOutcome::NonExistent` when the Ship identifier is unknown or disconnected.
    fn send_to_ship(&mut self, ship_id: ShipId, message: AdmiraltyToShip<T>) -> CommsOutcome<AdmiraltyToShip<T>>;

    /// Receives a Ship's submission for its open round.
    ///
    /// Submissions for another round are discarded while the open-round deadline is active.
    /// A disconnected Ship is removed from the Admiralty's channel map.
    ///
    /// # Arguments
    ///
    /// * `ship_id` - Identifier of the submitting Ship.
    ///
    /// # Returns
    ///
    /// * `CommsOutcome::Success(Some(message))` for a submission matching the open round.
    /// * `CommsOutcome::TimeOut` when the deadline passes or no round is open.
    /// * `CommsOutcome::NonExistent` when the Ship identifier is unknown or disconnected.
    fn receive_from_ship(&mut self, ship_id: ShipId) -> CommsOutcome<ShipToAdmiralty>;

    /// Sends a message to the Cartographer.
    ///
    /// # Arguments
    ///
    /// * `message` - Message to send.
    ///
    /// # Returns
    ///
    /// * `CommsOutcome::Success(None)` when the message was sent.
    /// * `CommsOutcome::Full` when the channel has no available buffer slot.
    /// * `CommsOutcome::NonExistent` when the Cartographer is disconnected.
    fn send_to_cartographer(&mut self, message: AdmiraltyToCartographer) -> CommsOutcome<AdmiraltyToCartographer>;

    /// Attempts to receive the next queued Cartographer message, waiting at most 50 ms.
    ///
    /// This is intended for use while the game is running.
    ///
    /// # Returns
    ///
    /// * `CommsOutcome::Success(Some(message))` when a message was received.
    /// * `CommsOutcome::TimeOut` when no message arrived within 50 ms.
    /// * `CommsOutcome::NonExistent` when the Cartographer has disconnected.
    fn try_receive_from_cartographer(&mut self) -> CommsOutcome<CartographerToAdmiralty>;

    /// Blocks until the Cartographer sends a message or disconnects.
    ///
    /// Intended to be called while the game is paused.
    ///
    /// If no message arrives within 500 ms, the implementation prints a warning and
    /// continues waiting.
    ///
    /// # Returns
    ///
    /// * `CommsOutcome::Success(Some(message))` when a message was received.
    /// * `CommsOutcome::NonExistent` when the Cartographer disconnected; the game should resume.
    fn wait_receive_from_cartographer(&mut self) -> CommsOutcome<CartographerToAdmiralty>;
}

/// # Admiralty channel manager
///
/// Manages the channels used by the Admiralty to communicate with Ships and
/// the Cartographer.
///
/// Stores:
///
/// - A [`BTreeMap`] from each [`ShipId`] to that Ship's communication channel.
/// - The communication channel for the Cartographer.
/// - Each Ship's currently open round and its submission deadline.
/// - The maximum buffer capacity of the communication channels.
pub struct AdmiraltyChannelManager<T: Map + Clone + PartialEq + Send> {
    /// A `BTreeMap` that maps a `ShipId` to its respective channels that allow the Admiralty to communicate with that Ship.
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
