//! Implementation of the channel generation interfaces.
//!
//! This module handles the creation of bounded communication channels,
//! the assembly of bidirectional communication endpoints, and their
//! distribution among the game participants.

use std::collections::BTreeMap;

use crossbeam_channel::{Receiver, Sender, bounded};
use geometry::Map;
use shared::ShipId;

use crate::{
    channels::{
        channel_generation::{AdmiraltyEndpoints, ChannelGeneration, ChannelGenerationInterface, ChannelGenerator},
        channel_types::{
            AdmiraltyToCartographerChannel, AdmiraltyToShipChannel, CartographerToAdmiraltyChannel,
            ShipToAdmiraltyChannel,
        },
    },
    messages::message_types::{AdmiraltyToCartographer, AdmiraltyToShip, CartographerToAdmiralty, ShipToAdmiralty},
};

/// Implements the low-level channel generation mechanisms using
/// bounded Crossbeam channels.
///
/// Each communication direction has an independent channel with
/// a configurable buffer capacity.
impl<T: Map + Clone + PartialEq + Send> ChannelGeneration<T> for ChannelGenerator<T> {
    /// Creates a bounded channel carrying messages from the Admiralty
    /// to a Ship.
    ///
    /// # Arguments
    ///
    /// * `channel_capacity` - Maximum number of buffered messages.
    ///
    /// # Returns
    ///
    /// The Admiralty-owned sender and Ship-owned receiver.
    fn generate_channels_admiralty_to_ship(
        channel_capacity: usize,
    ) -> (Sender<AdmiraltyToShip<T>>, Receiver<AdmiraltyToShip<T>>) {
        bounded::<AdmiraltyToShip<T>>(channel_capacity)
    }

    /// Creates a bounded channel carrying messages from a Ship
    /// to the Admiralty.
    ///
    /// # Arguments
    ///
    /// * `channel_capacity` - Maximum number of buffered messages.
    ///
    /// # Returns
    ///
    /// The Ship-owned sender and Admiralty-owned receiver.
    fn generate_channels_ship_to_admiralty(
        channel_capacity: usize,
    ) -> (Sender<ShipToAdmiralty>, Receiver<ShipToAdmiralty>) {
        bounded::<ShipToAdmiralty>(channel_capacity)
    }

    /// Creates a bounded channel carrying messages from the Admiralty
    /// to the Cartographer.
    ///
    /// # Arguments
    ///
    /// * `channel_capacity` - Maximum number of buffered messages.
    ///
    /// # Returns
    ///
    /// The Admiralty-owned sender and Cartographer-owned receiver.
    fn generate_channels_admiralty_to_cartographer(
        channel_capacity: usize,
    ) -> (Sender<AdmiraltyToCartographer>, Receiver<AdmiraltyToCartographer>) {
        bounded::<AdmiraltyToCartographer>(channel_capacity)
    }

    /// Creates a bounded channel carrying messages from the Cartographer
    /// to the Admiralty.
    ///
    /// # Arguments
    ///
    /// * `channel_capacity` - Maximum number of buffered messages.
    ///
    /// # Returns
    ///
    /// The Cartographer-owned sender and Admiralty-owned receiver.
    fn generate_channels_cartographer_to_admiralty(
        channel_capacity: usize,
    ) -> (Sender<CartographerToAdmiralty>, Receiver<CartographerToAdmiralty>) {
        bounded::<CartographerToAdmiralty>(channel_capacity)
    }

    /// Generates a bidirectional communication link for each Ship.
    ///
    /// Each participant receives a sender for outgoing messages and
    /// a receiver for incoming messages.
    ///
    /// # Returns
    ///
    /// A tuple containing:
    ///
    /// 1. The communication endpoints owned by the Ships.
    /// 2. The corresponding communication endpoints owned by the Admiralty.
    ///
    /// Both collections are indexed by `ShipId`.
    fn generate_ship_channels<U: Iterator<Item = ShipId>>(
        ship_ids: U,
        channel_capacity: usize,
    ) -> (
        BTreeMap<ShipId, ShipToAdmiraltyChannel<T>>,
        BTreeMap<ShipId, AdmiraltyToShipChannel<T>>,
    ) {
        // Store the endpoints separately according to their future owners.
        let mut ship_to_admiralty_channels = BTreeMap::new();
        let mut admirality_to_ship_channels = BTreeMap::new();

        for ship_id in ship_ids {
            // Create two independent channels, one for each
            // direction of communication.
            let (to_ship_sender, to_ship_receiver) = Self::generate_channels_admiralty_to_ship(channel_capacity);
            let (from_ship_sender, from_ship_receiver) = Self::generate_channels_ship_to_admiralty(channel_capacity);

            // Ship endpoint:
            // - Sends ShipToAdmiralty messages.
            // - Receives AdmiraltyToShip messages.
            ship_to_admiralty_channels.insert(ship_id, ShipToAdmiraltyChannel::new(from_ship_sender, to_ship_receiver));

            // Admiralty endpoint:
            // - Sends AdmiraltyToShip messages.
            // - Receives ShipToAdmiralty messages.
            admirality_to_ship_channels
                .insert(ship_id, AdmiraltyToShipChannel::new(to_ship_sender, from_ship_receiver));
        }

        // Return the two endpoint collections for subsequent distribution.
        (ship_to_admiralty_channels, admirality_to_ship_channels)
    }

    /// Generates the bidirectional communication link between
    /// the Admiralty and the Cartographer.
    ///
    /// # Arguments
    ///
    /// * `channel_capacity` - Maximum number of buffered messages in each
    ///   direction.
    ///
    /// # Returns
    ///
    /// A tuple containing the Cartographer endpoint followed
    /// by the corresponding Admiralty endpoint.
    fn generate_cartographer_channels(
        channel_capacity: usize,
    ) -> (CartographerToAdmiraltyChannel, AdmiraltyToCartographerChannel) {
        // Create the channel used to send messages to the Cartographer.
        let (to_cartographer_sender, to_cartographer_receiver) =
            Self::generate_channels_admiralty_to_cartographer(channel_capacity);

        // Create the channel used to send messages to the Admiralty.
        let (from_cartographer_sender, from_cartographer_receiver) =
            Self::generate_channels_cartographer_to_admiralty(channel_capacity);

        // Combine complementary senders and receivers into two
        // bidirectional endpoints, one for each participant.
        (
            CartographerToAdmiraltyChannel::new(from_cartographer_sender, to_cartographer_receiver),
            AdmiraltyToCartographerChannel::new(to_cartographer_sender, from_cartographer_receiver),
        )
    }
}

/// Implements the public interface for generating and distributing
/// communication endpoints.
///
/// Endpoints are temporarily stored within the generator and moved
/// to their corresponding participants when requested, preventing
/// the same endpoint from being retrieved more than once.
impl<T: Map + Clone + PartialEq + Send> ChannelGenerationInterface<T> for ChannelGenerator<T> {
    /// Initializes the complete communication infrastructure for
    /// the supplied Ships, the Admiralty, and the Cartographer.
    ///
    /// All channels are created before their endpoints are distributed
    /// to the corresponding participants.
    fn generate_channels<U: Iterator<Item = ShipId>>(ship_ids: U, channel_capacity: usize) -> ChannelGenerator<T> {
        // Generate the communication endpoints for all participating Ships.
        let (ship_endpoints, admirality_enpoints_ship) = Self::generate_ship_channels(ship_ids, channel_capacity);

        // Generate the communication endpoints for the Cartographer.
        let (cartographer_endpoint, admirality_enpoint_cartographer) =
            Self::generate_cartographer_channels(channel_capacity);

        // Store all endpoints and retain the channel configuration
        // for subsequent initialization of the communication interfaces.
        ChannelGenerator {
            // The Admiralty owns one endpoint for each Ship
            // and one endpoint for the Cartographer.
            admiralty_endpoints: Some(AdmiraltyEndpoints {
                ships: admirality_enpoints_ship,
                cartographer: admirality_enpoint_cartographer,
            }),

            ships_endpoints: ship_endpoints,
            cartographer_endpoint: Some(cartographer_endpoint),
            channel_capacity,
        }
    }

    /// Transfers ownership of all Admiralty communication endpoints
    /// to the caller.
    ///
    /// # Returns
    ///
    /// The endpoints owned by the Admiralty for communicating with every
    /// generated Ship and the Cartographer.
    ///
    /// # Panics
    ///
    /// Panics if the endpoints have already been assigned.
    fn get_admiralty_endpoints(&mut self) -> AdmiraltyEndpoints<T> {
        // Option::take moves the endpoints out of the generator,
        // replacing the stored value with None.
        match self.admiralty_endpoints.take() {
            Some(endpoints) => endpoints,
            None => panic!("Admiralty endpoints have already been assigned"),
        }
    }

    /// Transfers ownership of the communication endpoint associated
    /// with the specified Ship identifier.
    ///
    /// # Arguments
    ///
    /// * `shipid` - Identifier of the Ship whose endpoint is requested.
    ///
    /// # Returns
    ///
    /// The endpoint assigned to `shipid`.
    ///
    /// # Panics
    ///
    /// Panics if the Ship identifier is unknown or its endpoint
    /// has already been assigned.
    fn get_ship_endpoint(&mut self, shipid: ShipId) -> ShipToAdmiraltyChannel<T> {
        // Removing the entry transfers ownership to the caller
        // and prevents subsequent retrieval of the same endpoint.
        match self.ships_endpoints.remove(&shipid) {
            Some(channel) => channel,
            None => panic!(
                "ShipId {shipid:?} does not exist in the generated channels. Probably it has already been assigned"
            ),
        }
    }

    /// Transfers ownership of the Cartographer communication endpoint
    /// to the caller.
    ///
    /// # Returns
    ///
    /// The Cartographer communication endpoint.
    ///
    /// # Panics
    ///
    /// Panics if the endpoint has already been assigned.
    fn get_cartographer_endpoint(&mut self) -> CartographerToAdmiraltyChannel {
        // Extract the endpoint and leave None in its place,
        // preventing repeated assignment.
        match self.cartographer_endpoint.take() {
            Some(channel) => channel,
            None => panic!("Cartographer endpoint has already been assigned"),
        }
    }
}
