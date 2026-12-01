use std::collections::BTreeMap;

use crossbeam_channel::{Receiver, Sender, bounded};
use geometry::Map;
use shared::ShipId;

use crate::{
    channels::{
        channel_generation::{AdmiraltyEndpoints, ChannelGeneration, ChannelGenerationInterface, ChannelGenerator},
        channel_types::*,
    },
    messages::message_types::*,
};

impl<T: Map + Clone + PartialEq + Eq> ChannelGeneration<T> for ChannelGenerator<T> {
    /// Generates the tuple (Sender, Receiver) for the channel : **Admiralty -> Ship**
    fn generate_channels_admiralty_to_ship(
        channel_capacity: usize,
    ) -> (Sender<AdmiraltyToShip<T>>, Receiver<AdmiraltyToShip<T>>) {
        bounded::<AdmiraltyToShip<T>>(channel_capacity)
    }

    /// Generates the tuple (Sender, Receiver) for the channel : **Ship -> Admiralty**
    fn generate_channels_ship_to_admiralty(
        channel_capacity: usize,
    ) -> (Sender<ShipToAdmiralty>, Receiver<ShipToAdmiralty>) {
        bounded::<ShipToAdmiralty>(channel_capacity)
    }

    /// Generates the tuple (Sender, Receiver) for the channel : **Admiralty -> Cartographer**
    fn generate_channels_admiralty_to_cartographer(
        channel_capacity: usize,
    ) -> (Sender<AdmiraltyToCartographer>, Receiver<AdmiraltyToCartographer>) {
        bounded::<AdmiraltyToCartographer>(channel_capacity)
    }

    /// Generates the tuple (Sender, Receiver) for the channel : **Cartographer -> Admiralty**
    fn generate_channels_cartographer_to_admiralty(
        channel_capacity: usize,
    ) -> (Sender<CartographerToAdmiralty>, Receiver<CartographerToAdmiralty>) {
        bounded::<CartographerToAdmiralty>(channel_capacity)
    }

    /// Generates the channels for each ship.
    ///
    /// # Returns
    /// Returns two BTreeMap in a tuple :
    /// 1. Contains the channels used by the Admiralty to talk to each ship.
    /// 2. Contains the channels used by each ship to talk to the Admiralty.
    fn generate_ship_channels<U: Iterator<Item = ShipId>>(
        ship_ids: U,
        channel_capacity: usize,
    ) -> (
        BTreeMap<ShipId, ShipToAdmiraltyChannel<T>>,
        BTreeMap<ShipId, AdmiraltyToShipChannel<T>>,
    ) {
        let mut ship_to_admiralty_channels = BTreeMap::new();
        let mut admirality_to_ship_channels = BTreeMap::new();

        for ship_id in ship_ids {
            let (to_ship_sender, to_ship_receiver) = Self::generate_channels_admiralty_to_ship(channel_capacity);
            let (from_ship_sender, from_ship_receiver) = Self::generate_channels_ship_to_admiralty(channel_capacity);

            ship_to_admiralty_channels.insert(ship_id, ShipToAdmiraltyChannel::new(from_ship_sender, to_ship_receiver));
            admirality_to_ship_channels
                .insert(ship_id, AdmiraltyToShipChannel::new(to_ship_sender, from_ship_receiver));
        }

        (ship_to_admiralty_channels, admirality_to_ship_channels)
    }

    /// Generates the channels for the cartographer.
    fn generate_cartographer_channels(
        channel_capacity: usize,
    ) -> (CartographerToAdmiraltyChannel, AdmiraltyToCartographerChannel) {
        let (to_cartographer_sender, to_cartographer_receiver) =
            Self::generate_channels_admiralty_to_cartographer(channel_capacity);
        let (from_cartographer_sender, from_cartographer_receiver) =
            Self::generate_channels_cartographer_to_admiralty(channel_capacity);

        (
            CartographerToAdmiraltyChannel::new(from_cartographer_sender, to_cartographer_receiver),
            AdmiraltyToCartographerChannel::new(to_cartographer_sender, from_cartographer_receiver),
        )
    }
}

impl<T: Map + Clone + PartialEq + Eq> ChannelGenerationInterface<T> for ChannelGenerator<T> {
    fn generate_channels<U: Iterator<Item = ShipId>>(
        ship_ids: U,
        channel_capacity: usize,
        channel_deadline: u64,
    ) -> ChannelGenerator<T> {
        let (ship_endpoints, admirality_enpoints_ship) = Self::generate_ship_channels(ship_ids, channel_capacity);
        let (cartographer_endpoint, admirality_enpoint_cartographer) =
            Self::generate_cartographer_channels(channel_capacity);

        ChannelGenerator {
            admiralty_endpoints: Some(AdmiraltyEndpoints {
                ships: admirality_enpoints_ship,
                cartographer: admirality_enpoint_cartographer,
            }),
            ships_endpoints: ship_endpoints,
            cartographer_endpoint: Some(cartographer_endpoint),
            channel_capacity,
            channel_deadline,
        }
    }

    fn get_admiralty_endpoints(&mut self) -> AdmiraltyEndpoints<T> {
        match self.admiralty_endpoints.take() {
            Some(endpoints) => endpoints,
            None => panic!("Admiralty endpoints have already been assigned"),
        }
    }

    fn get_ship_endpoint(&mut self, shipid: ShipId) -> ShipToAdmiraltyChannel<T> {
        match self.ships_endpoints.remove(&shipid) {
            Some(channel) => channel,
            None => panic!(
                "ShipId {:?} does not exist in the generated channels. Probably it has already been assigned",
                shipid
            ),
        }
    }

    fn get_cartographer_endpoint(&mut self) -> CartographerToAdmiraltyChannel {
        match self.cartographer_endpoint.take() {
            Some(channel) => channel,
            None => panic!("Cartographer endpoint has already been assigned"),
        }
    }
}
