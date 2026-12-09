use std::collections::BTreeMap;

use geometry::Map;
use shared::ShipId;

use super::admiralty::*;
use super::cartographer::*;
use super::ship::*;
use crate::channels::channel_generation::*;

pub fn generate_all_channel_managers<T: Map + Clone + PartialEq + Send>(
    channel_capacity: usize,
    channel_deadline: u64,
) -> (
    AdmiraltyChannelManager<T>,
    BTreeMap<ShipId, ShipChannelManager<T>>,
    CartographerChannelManager,
) {
    let ship_ids = ShipId::ALL;

    let mut channel_generator =
        ChannelGenerator::<T>::generate_channels(ship_ids.into_iter().clone(), channel_capacity, channel_deadline);

    let admiralty_channel_manager = AdmiraltyChannelManager::new(&mut channel_generator);
    let mut ship_channel_managers: BTreeMap<ShipId, ShipChannelManager<T>> = BTreeMap::new();

    for ship_id in ship_ids {
        let ship_channel_manager = ShipChannelManager::new(&mut channel_generator, ship_id);
        ship_channel_managers.insert(ship_id, ship_channel_manager);
    }

    let cartographer_channel_manager = CartographerChannelManager::new(&mut channel_generator);

    (
        admiralty_channel_manager,
        ship_channel_managers,
        cartographer_channel_manager,
    )
}
