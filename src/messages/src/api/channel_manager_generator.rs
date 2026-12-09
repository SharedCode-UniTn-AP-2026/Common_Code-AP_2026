use std::collections::BTreeMap;

use geometry::Map;
use shared::ShipId;

use super::admiralty::AdmiraltyChannelManager;
use super::cartographer::CartographerChannelManager;
use super::ship::ShipChannelManager;
use crate::channels::channel_generation::{ChannelGenerationInterface, ChannelGenerator};

/// # Generate all channel managers
///
/// Creates communication channels for the Admiralty, every Ship in
/// [`ShipId::ALL`], and the Cartographer, then assigns each endpoint to its
/// corresponding channel manager. This centralizes endpoint assignment and
/// prevents channels from being left unassigned or assigned more than once.
///
/// # Arguments
///
/// * `channel_capacity` - Maximum number of messages that each communication
///   channel can buffer.
///
/// # Returns
///
/// A tuple containing:
///
/// 1. The Admiralty channel manager.
/// 2. A `BTreeMap` of Ship channel managers, indexed by [`ShipId`].
/// 3. The Cartographer channel manager.
#[must_use]
pub fn generate_all_channel_managers<T: Map + Clone + PartialEq + Send>(
    channel_capacity: usize,
) -> (
    AdmiraltyChannelManager<T>,
    BTreeMap<ShipId, ShipChannelManager<T>>,
    CartographerChannelManager,
) {
    let ship_ids = ShipId::ALL;

    let mut channel_generator = ChannelGenerator::<T>::generate_channels(ship_ids.into_iter(), channel_capacity);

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
