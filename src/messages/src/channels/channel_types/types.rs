//! Bidirectional communication endpoint types for the game participants.
//!
//! Each endpoint encapsulates a sender (`tx`) for outgoing messages
//! and a receiver (`rx`) for incoming messages.
//!
//! Complementary endpoints are connected through two independent
//! unidirectional channels.
//!
//! The message types associated with each endpoint ensure that only
//! messages defined for the corresponding communication direction
//! can be sent or received.

use crossbeam_channel::{Receiver, Sender};
use geometry::Map;

use crate::messages::message_types::{
    AdmiraltyToCartographer, AdmiraltyToShip, CartographerToAdmiralty, ShipToAdmiralty,
};

/// Bidirectional communication endpoint owned by a Ship.
///
/// Allows the Ship to submit actions and outgoing messages to the
/// Admiralty and receive game-related messages in return.
///
/// The generic parameter `T` represents the map implementation
/// used in messages received from the Admiralty.
pub struct ShipToAdmiraltyChannel<T: Map + Clone + PartialEq + Send> {
    /// Sender for outgoing messages directed to the Admiralty.
    pub tx: Sender<ShipToAdmiralty>,

    /// Receiver for incoming messages sent by the Admiralty.
    pub rx: Receiver<AdmiraltyToShip<T>>,
}

impl<T: Map + Clone + PartialEq + Send> ShipToAdmiraltyChannel<T> {
    /// Constructs a Ship communication endpoint from an existing
    /// sender and receiver.
    ///
    /// # Arguments
    ///
    /// * `tx` - Sender for messages directed to the Admiralty.
    /// * `rx` - Receiver for messages originating from the Admiralty.
    ///
    /// # Returns
    ///
    /// A bidirectional endpoint owned by the Ship.
    #[must_use]
    pub fn new(tx: Sender<ShipToAdmiralty>, rx: Receiver<AdmiraltyToShip<T>>) -> Self {
        Self { tx, rx }
    }
}

/// Bidirectional communication endpoint owned by the Admiralty
/// for communication with a specific Ship.
///
/// Allows the Admiralty to send game-related messages to the Ship
/// and receive its submissions.
///
/// This endpoint is the counterpart of `ShipToAdmiraltyChannel`.
///
/// The generic parameter `T` represents the map implementation
/// used in messages sent to the Ship.
pub struct AdmiraltyToShipChannel<T: Map + Clone + PartialEq + Send> {
    /// Sender for outgoing messages directed to the Ship.
    pub tx: Sender<AdmiraltyToShip<T>>,

    /// Receiver for incoming messages originating from the Ship.
    pub rx: Receiver<ShipToAdmiralty>,
}

impl<T: Map + Clone + PartialEq + Send> AdmiraltyToShipChannel<T> {
    /// Constructs an Admiralty communication endpoint for a specific
    /// Ship using an existing sender and receiver.
    ///
    /// # Arguments
    ///
    /// * `tx` - Sender for messages directed to the Ship.
    /// * `rx` - Receiver for messages originating from the Ship.
    ///
    /// # Returns
    ///
    /// A bidirectional endpoint owned by the Admiralty for this Ship.
    #[must_use]
    pub fn new(tx: Sender<AdmiraltyToShip<T>>, rx: Receiver<ShipToAdmiralty>) -> Self {
        Self { tx, rx }
    }
}

/// Bidirectional communication endpoint owned by the Cartographer.
///
/// Allows the Cartographer to send control commands to the Admiralty
/// and receive game snapshots and other protocol messages.
///
/// This endpoint is the counterpart of `AdmiraltyToCartographerChannel`.
pub struct CartographerToAdmiraltyChannel {
    /// Sender for outgoing control messages directed to the Admiralty.
    pub tx: Sender<CartographerToAdmiralty>,

    /// Receiver for incoming messages originating from the Admiralty.
    pub rx: Receiver<AdmiraltyToCartographer>,
}

impl CartographerToAdmiraltyChannel {
    /// Constructs a Cartographer communication endpoint from an
    /// existing sender and receiver.
    ///
    /// # Arguments
    ///
    /// * `tx` - Sender for messages directed to the Admiralty.
    /// * `rx` - Receiver for messages originating from the Admiralty.
    ///
    /// # Returns
    ///
    /// A bidirectional endpoint owned by the Cartographer.
    #[must_use]
    pub fn new(tx: Sender<CartographerToAdmiralty>, rx: Receiver<AdmiraltyToCartographer>) -> Self {
        Self { tx, rx }
    }
}

/// Bidirectional communication endpoint owned by the Admiralty
/// for communication with the Cartographer.
///
/// Allows the Admiralty to provide game information to the Cartographer
/// and receive its control commands.
///
/// This endpoint is the counterpart of `CartographerToAdmiraltyChannel`.
pub struct AdmiraltyToCartographerChannel {
    /// Sender for outgoing messages directed to the Cartographer.
    pub tx: Sender<AdmiraltyToCartographer>,

    /// Receiver for incoming control messages originating
    /// from the Cartographer.
    pub rx: Receiver<CartographerToAdmiralty>,
}

impl AdmiraltyToCartographerChannel {
    /// Constructs an Admiralty communication endpoint for the
    /// Cartographer using an existing sender and receiver.
    ///
    /// # Arguments
    ///
    /// * `tx` - Sender for messages directed to the Cartographer.
    /// * `rx` - Receiver for messages originating from the Cartographer.
    ///
    /// # Returns
    ///
    /// A bidirectional endpoint owned by the Admiralty.
    #[must_use]
    pub fn new(tx: Sender<AdmiraltyToCartographer>, rx: Receiver<CartographerToAdmiralty>) -> Self {
        Self { tx, rx }
    }
}
