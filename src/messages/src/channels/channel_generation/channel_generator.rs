//! Defines the channel generation infrastructure used to establish
//! communication between the Admiralty, Ships, and the Cartographer.
//!
//! Each bidirectional communication link consists of two independent
//! bounded channels, one for each direction of communication.

use std::collections::BTreeMap;

use crossbeam_channel::{Receiver, Sender};
use geometry::Map;
use shared::ShipId;

use crate::{
    channels::channel_types::{
        AdmiraltyToCartographerChannel, AdmiraltyToShipChannel, CartographerToAdmiraltyChannel, SentSubmission,
        ShipToAdmiraltyChannel,
    },
    messages::message_types::{AdmiraltyToCartographer, AdmiraltyToShip, CartographerToAdmiralty},
};

/// Groups all communication endpoints owned by the Admiralty.
///
/// The Admiralty maintains a dedicated bidirectional communication
/// link with each Ship and with the Cartographer.
///
/// The generic parameter `T` represents the map implementation
/// used by the communication protocol.
pub struct AdmiraltyEndpoints<T: Map + Clone + PartialEq + Send> {
    /// Communication endpoints for each Ship, indexed by its unique identifier.
    pub ships: BTreeMap<ShipId, AdmiraltyToShipChannel<T>>,

    /// Communication endpoint for exchanging messages with the Cartographer.
    pub cartographer: AdmiraltyToCartographerChannel,
}

/// Generates and temporarily stores the communication endpoints
/// required by all game participants.
///
/// Each endpoint is transferred to its corresponding participant
/// when requested and removed from the generator's internal storage.
///
/// This ensures that each endpoint is assigned only once
/// through the channel generation interface.
pub struct ChannelGenerator<T: Map + Clone + PartialEq + Send> {
    /// Stores the Admiralty endpoints until they are assigned.
    /// Becomes `None` after extraction.
    pub(super) admiralty_endpoints: Option<AdmiraltyEndpoints<T>>,

    /// Stores the unassigned Ship endpoints, indexed by Ship identifier.
    /// Each entry is removed when its endpoint is assigned.
    pub(super) ships_endpoints: BTreeMap<ShipId, ShipToAdmiraltyChannel<T>>,

    /// Stores the Cartographer endpoint until it is assigned.
    /// Becomes `None` after extraction.
    pub(super) cartographer_endpoint: Option<CartographerToAdmiraltyChannel>,

    /// Maximum number of messages that each bounded channel can buffer.
    pub(crate) channel_capacity: usize,
}

/// Internal interface for creating communication channels.
///
/// Provides low-level methods for generating unidirectional channels
/// and combining their endpoints into bidirectional communication links.
pub(super) trait ChannelGeneration<T: Map + Clone + PartialEq + Send> {
    /// Creates a bounded channel for messages sent from the Admiralty
    /// to a Ship.
    ///
    /// # Arguments
    ///
    /// * `channel_capacity` - Maximum number of buffered messages.
    ///
    /// # Returns
    ///
    /// The Admiralty-owned sender followed by the Ship-owned receiver.
    fn generate_channels_admiralty_to_ship(
        channel_capacity: usize,
    ) -> (Sender<AdmiraltyToShip<T>>, Receiver<AdmiraltyToShip<T>>);

    /// Creates a bounded channel for messages sent from a Ship
    /// to the Admiralty.
    ///
    /// # Arguments
    ///
    /// * `channel_capacity` - Maximum number of buffered messages.
    ///
    /// # Returns
    ///
    /// The Ship-owned sender followed by the Admiralty-owned receiver.
    fn generate_channels_ship_to_admiralty(
        channel_capacity: usize,
    ) -> (Sender<SentSubmission>, Receiver<SentSubmission>);

    /// Creates a bounded channel for messages sent from the Admiralty
    /// to the Cartographer.
    ///
    /// # Arguments
    ///
    /// * `channel_capacity` - Maximum number of buffered messages.
    ///
    /// # Returns
    ///
    /// The Admiralty-owned sender followed by the Cartographer-owned receiver.
    fn generate_channels_admiralty_to_cartographer(
        channel_capacity: usize,
    ) -> (Sender<AdmiraltyToCartographer>, Receiver<AdmiraltyToCartographer>);

    /// Creates a bounded channel for messages sent from the Cartographer
    /// to the Admiralty.
    ///
    /// # Arguments
    ///
    /// * `channel_capacity` - Maximum number of buffered messages.
    ///
    /// # Returns
    ///
    /// The Cartographer-owned sender followed by the Admiralty-owned receiver.
    fn generate_channels_cartographer_to_admiralty(
        channel_capacity: usize,
    ) -> (Sender<CartographerToAdmiralty>, Receiver<CartographerToAdmiralty>);

    /// Creates a dedicated bidirectional communication link between
    /// the Admiralty and each Ship provided by the iterator.
    ///
    /// Each link consists of two independent bounded channels
    /// with the same capacity.
    ///
    /// # Arguments
    ///
    /// * `ship_ids` - Iterator over the identifiers of participating Ships.
    /// * `channel_capacity` - Maximum buffer capacity of each channel.
    ///
    /// # Returns
    ///
    /// A tuple containing two `BTreeMap` collections:
    ///
    /// 1. Endpoints owned by the Ships for communication with the Admiralty.
    /// 2. Endpoints owned by the Admiralty for communication with each Ship.
    ///
    /// Both collections are indexed by `ShipId`.
    fn generate_ship_channels<U: Iterator<Item = ShipId>>(
        ship_ids: U,
        channel_capacity: usize,
    ) -> (
        BTreeMap<ShipId, ShipToAdmiraltyChannel<T>>,
        BTreeMap<ShipId, AdmiraltyToShipChannel<T>>,
    );

    /// Creates a bidirectional communication link between the
    /// Admiralty and the Cartographer.
    ///
    /// The link consists of two bounded channels with the same capacity.
    ///
    /// # Arguments
    ///
    /// * `channel_capacity` - Maximum number of buffered messages in each
    ///   direction.
    ///
    /// # Returns
    ///
    /// A tuple containing:
    ///
    /// 1. The endpoint owned by the Cartographer.
    /// 2. The endpoint owned by the Admiralty.
    fn generate_cartographer_channels(
        channel_capacity: usize,
    ) -> (CartographerToAdmiraltyChannel, AdmiraltyToCartographerChannel);
}

/// Public interface for generating and distributing communication
/// endpoints to game participants.
///
/// Provides a high-level abstraction over channel creation,
/// allowing participants to obtain their communication endpoints
/// without manually constructing senders and receivers.
///
/// Each endpoint can be retrieved only once.
pub trait ChannelGenerationInterface<T: Map + Clone + PartialEq + Send> {
    /// Initializes a channel generator containing all communication
    /// endpoints required by the Admiralty, Ships, and Cartographer.
    ///
    /// Creates a dedicated bidirectional link for each Ship and
    /// an additional link for the Cartographer.
    ///
    /// # Arguments
    ///
    /// * `ship_ids` - Iterator over the identifiers of participating Ships.
    /// * `channel_capacity` - Maximum buffer capacity of each channel.
    ///
    /// # Returns
    ///
    /// A channel generator containing all generated endpoints
    /// and their associated configuration.
    fn generate_channels<U: Iterator<Item = ShipId>>(ship_ids: U, channel_capacity: usize) -> ChannelGenerator<T>;

    /// Transfers ownership of all Admiralty communication endpoints
    /// to the caller.
    ///
    /// Includes the endpoints associated with every generated Ship
    /// and the Cartographer.
    ///
    /// # Panics
    ///
    /// Panics if the Admiralty endpoints have already been assigned.
    fn get_admiralty_endpoints(&mut self) -> AdmiraltyEndpoints<T>;

    /// Transfers ownership of the communication endpoint associated
    /// with the specified Ship to the caller.
    ///
    /// The endpoint is removed from the generator's internal collection
    /// to prevent repeated assignment.
    ///
    /// # Arguments
    ///
    /// * `shipid` - Identifier of the Ship requesting its endpoint.
    ///
    /// # Returns
    ///
    /// The communication endpoint assigned to `shipid`.
    ///
    /// # Panics
    ///
    /// Panics if the specified Ship identifier does not exist
    /// or if its endpoint has already been assigned.
    fn get_ship_endpoint(&mut self, shipid: ShipId) -> ShipToAdmiraltyChannel<T>;

    /// Transfers ownership of the Cartographer communication endpoint
    /// to the caller.
    ///
    /// # Returns
    ///
    /// The Cartographer communication endpoint.
    ///
    /// # Panics
    ///
    /// Panics if the Cartographer endpoint has already been assigned.
    fn get_cartographer_endpoint(&mut self) -> CartographerToAdmiraltyChannel;
}
