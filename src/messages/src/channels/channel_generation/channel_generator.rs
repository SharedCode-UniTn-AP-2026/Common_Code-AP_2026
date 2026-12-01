use std::collections::BTreeMap;

use crossbeam_channel::{Receiver, Sender};
use geometry::Map;
use shared::ShipId;

use crate::{channels::channel_types::*, messages::message_types::*};

pub struct AdmiraltyEndpoints<T: Map + Clone + PartialEq + Eq> {
    pub ships: BTreeMap<ShipId, AdmiraltyToShipChannel<T>>,
    pub cartographer: AdmiraltyToCartographerChannel,
}

pub struct ChannelGenerator<T: Map + Clone + PartialEq + Eq> {
    pub(super) admiralty_endpoints: Option<AdmiraltyEndpoints<T>>,
    pub(super) ships_endpoints: BTreeMap<ShipId, ShipToAdmiraltyChannel<T>>,
    pub(super) cartographer_endpoint: Option<CartographerToAdmiraltyChannel>,
    pub(crate) channel_capacity: usize,
    pub(crate) channel_deadline: u64,
}

pub(super) trait ChannelGeneration<T: Map + Clone + PartialEq + Eq> {
    /// Generates the tuple (Sender, Receiver) for the channel : **Admiralty -> Ship**
    fn generate_channels_admiralty_to_ship(
        channel_capacity: usize,
    ) -> (Sender<AdmiraltyToShip<T>>, Receiver<AdmiraltyToShip<T>>);

    /// Generates the tuple (Sender, Receiver) for the channel : **Ship -> Admiralty**
    fn generate_channels_ship_to_admiralty(
        channel_capacity: usize,
    ) -> (Sender<ShipToAdmiralty>, Receiver<ShipToAdmiralty>);

    /// Generates the tuple (Sender, Receiver) for the channel : **Admiralty -> Cartographer**
    fn generate_channels_admiralty_to_cartographer(
        channel_capacity: usize,
    ) -> (Sender<AdmiraltyToCartographer>, Receiver<AdmiraltyToCartographer>);

    /// Generates the tuple (Sender, Receiver) for the channel : **Cartographer -> Admiralty**
    fn generate_channels_cartographer_to_admiralty(
        channel_capacity: usize,
    ) -> (Sender<CartographerToAdmiralty>, Receiver<CartographerToAdmiralty>);

    /// Generates the channels for each ship.
    ///
    /// # Returns
    /// Returns two BTreeMaps in a tuple :
    /// 1. Contains the channels used by the Admiralty to talk to each ship.
    /// 2. Contains the channels used by each ship to talk to the Admiralty.
    fn generate_ship_channels<U: Iterator<Item = ShipId>>(
        ship_ids: U,
        channel_capacity: usize,
    ) -> (
        BTreeMap<ShipId, ShipToAdmiraltyChannel<T>>,
        BTreeMap<ShipId, AdmiraltyToShipChannel<T>>,
    );

    /// Generates the channels for the cartographer.
    fn generate_cartographer_channels(
        channel_capacity: usize,
    ) -> (CartographerToAdmiraltyChannel, AdmiraltyToCartographerChannel);
}
pub trait ChannelGenerationInterface<T: Map + Clone + PartialEq + Eq> {
    fn generate_channels<U: Iterator<Item = ShipId>>(
        ship_ids: U,
        channel_capacity: usize,
        channel_deadline: u64,
    ) -> ChannelGenerator<T>;
    fn get_admiralty_endpoints(&mut self) -> AdmiraltyEndpoints<T>;
    fn get_ship_endpoint(&mut self, shipid: ShipId) -> ShipToAdmiraltyChannel<T>;
    fn get_cartographer_endpoint(&mut self) -> CartographerToAdmiraltyChannel;
}
