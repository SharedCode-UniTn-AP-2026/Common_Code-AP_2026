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
    /// Intended to be used for system messages like `Welcome` and `GameOver`
    fn broadcast_to_ship(&mut self, message: AdmiraltyToShip<T>);
    /// Sends a message to a specific ship.
    fn send_to_ship(&mut self, ship_id: ShipId, message: AdmiraltyToShip<T>) -> CommsOutcome<AdmiraltyToShip<T>>;
    /// Receives the submission of a specific ship for the round opened by the last `RoundOpen`
    /// sent to it.
    ///
    /// The deadline is measured from the moment that `RoundOpen` was sent. Submissions for other
    /// rounds are discarded, the first submission for the open round is returned and later ones
    /// are discarded by the next call. Each `RoundOpen` allows one call: after it returns, further
    /// calls return `CommsOutcome::TimeOut` without waiting until the next `RoundOpen` is sent.
    fn receive_from_ship(&mut self, ship_id: ShipId) -> CommsOutcome<ShipToAdmiralty>;
    /// Sends a message to the cartographer.
    fn send_to_cartographer(&mut self, message: AdmiraltyToCartographer) -> CommsOutcome<AdmiraltyToCartographer>;
    /// Returns the next queued message from the cartographer without waiting.
    ///
    /// Intended to be called between rounds.
    fn try_receive_from_cartographer(&mut self) -> CommsOutcome<CartographerToAdmiralty>;
    /// Blocks until the cartographer sends a message.
    ///
    /// Intended to be called while the game is paused.
    fn wait_for_cartographer(&mut self) -> CommsOutcome<CartographerToAdmiralty>;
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
