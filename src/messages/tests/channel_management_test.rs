use ap_2026_common_code_messages::harness_prelude::*;
use geometry::{Cell, DefaultMap};
use shared::ShipId;

/// Tests the correct generation of channels and channel managers.
#[test]
fn channel_generation() {
    let ship_ids = ShipId::ALL;
    let mut chn_generator = ChannelGenerator::<DefaultMap>::generate_channels(ship_ids.into_iter(), 10);

    #[allow(unused_variables)]
    let adm = AdmiraltyChannelManager::new(&mut chn_generator);
    for i in 0..6 {
        #[allow(unused_variables)]
        let shp = ShipChannelManager::new(&mut chn_generator, ShipId(i));
    }
    #[allow(unused_variables)]
    let crt = CartographerChannelManager::new(&mut chn_generator);
}

/// Tests the correct generation of channels and their related data such as capacity and deadlines.
#[test]
fn channel_management() {
    let (adm, _, _) = generate_all_channel_managers::<DefaultMap>(10);

    assert_eq!(adm.get_channel_capacity(), 10);
}

/// Tests the impossibility of having two Ship channel managers of the same type (Admiralty, Ship, Cartographer) in the same channel generator, when generated without the help of the `generate_all_channel_managers` function.
#[test]
#[should_panic(
    expected = "ShipId ShipId(0) does not exist in the generated channels. Probably it has already been assigned"
)]
fn avoid_channel_duplication_ship() {
    let ship_ids = ShipId::ALL;
    let mut chn_generator = ChannelGenerator::<DefaultMap>::generate_channels(ship_ids.into_iter(), 10);

    #[allow(unused_variables)]
    let shp0 = ShipChannelManager::new(&mut chn_generator, ShipId(0));
    #[allow(unused_variables)]
    let shp1 = ShipChannelManager::new(&mut chn_generator, ShipId(0));
}

/// Tests the impossibility of having two Cartographer channel managers of the same type (Admiralty, Ship, Cartographer) in the same channel generator, when generated without the help of the `generate_all_channel_managers` function.
#[test]
#[should_panic(expected = "Cartographer endpoint has already been assigned")]
fn avoid_channel_duplication_cartographer() {
    let ship_ids = ShipId::ALL;
    let mut chn_generator = ChannelGenerator::<DefaultMap>::generate_channels(ship_ids.into_iter(), 10);

    #[allow(unused_variables)]
    let crt0 = CartographerChannelManager::new(&mut chn_generator);
    #[allow(unused_variables)]
    let crt1 = CartographerChannelManager::new(&mut chn_generator);
}

/// Tests the impossibility of having two Admiralty channel managers of the same type (Admiralty, Ship, Cartographer) in the same channel generator, when generated without the help of the `generate_all_channel_managers` function.
#[test]
#[should_panic(expected = "Admiralty endpoints have already been assigned")]
fn avoid_channel_duplication_admiralty() {
    let ship_ids = ShipId::ALL;
    let mut chn_generator = ChannelGenerator::<DefaultMap>::generate_channels(ship_ids.into_iter(), 10);

    #[allow(unused_variables)]
    let adm0 = AdmiraltyChannelManager::new(&mut chn_generator);
    #[allow(unused_variables)]
    let adm1 = AdmiraltyChannelManager::new(&mut chn_generator);
}

/// Tests general functionality of the generated channels and channel managers, by sending a message from the Admiralty to a Ship and verifying that it is correctly received.
///
/// Channel testing is better done in the `ship_api_test.rs`, `cartographer_api_test.rs` and `admiralty_api_test.rs` files, this test is just a sanity check to verify that the generated channels are functional.
#[test]
fn channel_function() {
    let ship_ids = ShipId::ALL;
    let mut chn_generator = ChannelGenerator::<DefaultMap>::generate_channels(ship_ids.into_iter(), 10);

    let adm = chn_generator.get_admiralty_endpoints();
    let shp = chn_generator.get_ship_endpoint(ShipId(0));

    match adm.ships.get(&ShipId(0)).unwrap().tx.send(AdmiraltyToShip::GameOver {
        round: 1,
        reason: EndReason::Declared,
        outcome: Some(Outcome::Declared {
            winner: ShipId(0),
            treasure: Cell { q: 1, r: 1 },
        }),
    }) {
        Ok(()) => {}
        Err(e) => panic!("Error sending message to ship: {e:?}"),
    }

    let res = shp.rx.try_recv().unwrap();

    println!("Received message from Admiralty: {res:?}");

    assert_eq!(
        res,
        AdmiraltyToShip::GameOver {
            round: 1,
            reason: EndReason::Declared,
            outcome: Some(Outcome::Declared {
                winner: ShipId(0),
                treasure: Cell { q: 1, r: 1 },
            }),
        }
    );
}
