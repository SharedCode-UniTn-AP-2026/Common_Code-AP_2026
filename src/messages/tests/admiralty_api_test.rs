use ap_2026_common_code_messages::harness_prelude::*;
mod common;
use common::{new_admiralty_to_cartographer, new_admiralty_to_ship, new_ship_to_admiralty};
use geometry::DefaultMap;
use shared::{ShipId, TurnToken};

use crate::common::new_admiralty_to_ship_unclonable;

/// Tests the communication flow Admiralty -> Cartographer.
///
/// Verifies that messages sent from the Admiralty to the Cartographer are **CORRECTLY RECIEVED** and match the expected content.
#[test]
fn comms_cartographer() {
    let (mut adm, _, cht) = generate_all_channel_managers::<DefaultMap>(10, 100);
    match adm.send_to_cartographer(new_admiralty_to_cartographer()) {
        CommsOutcome::Success(_) => {}
        CommsOutcome::Full => panic!("ADM->CHT FULL, message could not be sent."),
        CommsOutcome::TimeOut => panic!("ADM->CHT TIMEOUT, message could not be sent."),
        CommsOutcome::NonExistent => panic!("ADM->CHT NONEXISTENT, message could not be sent."),
    }

    match cht.receive_from_admiralty() {
        CommsOutcome::Success(rec) => match rec {
            Some(data) => assert_eq!(new_admiralty_to_cartographer(), data),
            None => panic!("ADM->CHT SUCCESS, but message is None."),
        },
        CommsOutcome::Full => panic!("ADM->CHT FULL, message could not be recv."),
        CommsOutcome::TimeOut => panic!("ADM->CHT TIMEOUT, message could not be recv."),
        CommsOutcome::NonExistent => panic!("ADM->CHT NONEXISTENT, message could not be recv."),
    }
}

/// Tests the communication flow Cartographer -> Admiralty.
///
/// Veifies that the Admiralty correctly panics if the Cartographer results **DISCONNECTED OR NON-EXISTENT**
#[test]
#[should_panic]
fn comms_cartographer_disconnected() {
    let (mut adm, _, _) = generate_all_channel_managers::<DefaultMap>(10, 100);

    match adm.send_to_cartographer(new_admiralty_to_cartographer()) {
        CommsOutcome::Success(_) => panic!("ADM->CHT SUCCESS, should have failed because cartographer does not exist."),
        CommsOutcome::Full => panic!("ADM->CHT FULL, message could not be sent."),
        CommsOutcome::TimeOut => panic!("ADM->CHT TIMEOUT, message could not be sent."),
        CommsOutcome::NonExistent => {}
    }
}

/// Tests the communication flow Cartographer -> Admiralty.
///
/// Veifies that the Admiralty correctly handles the Cartographer **HANGING OR NOT RESPONDING**
#[test]
fn comms_cartographer_hangs() {
    #[allow(unused_variables)]
    let (mut adm, _, cht) = generate_all_channel_managers::<DefaultMap>(10, 100);

    match adm.receive_from_cartographer() {
        CommsOutcome::Success(_) => {
            panic!("CHT->ADM SUCCESS, should have hanged here but somehow the result is a success.")
        }
        CommsOutcome::Full => panic!("CHT->ADM FULL, message could not be recv."),
        CommsOutcome::TimeOut => {}
        CommsOutcome::NonExistent => panic!("CHT->ADM NONEXISTENT, message could not be recv."),
    }
}

/// Tests the communication flow Cartographer -> Admiralty.
///
/// Veifies that the Admiralty correctly handles the Cartographer channel being **FULL**
#[test]
fn comms_cartographer_full() {
    #[allow(unused_variables)]
    let (mut adm, _, cht) = generate_all_channel_managers::<DefaultMap>(1, 100);

    match adm.send_to_cartographer(new_admiralty_to_cartographer()) {
        CommsOutcome::Success(_) => {}
        CommsOutcome::Full => panic!("ADM->CHT FULL, message could not be sent."),
        CommsOutcome::TimeOut => panic!("CHT->ADM TIMEOUT, message could not be recv."),
        CommsOutcome::NonExistent => panic!("CHT->ADM NONEXISTENT, message could not be recv."),
    }

    match adm.send_to_cartographer(new_admiralty_to_cartographer()) {
        CommsOutcome::Success(_) => {
            panic!("CHT->ADM SUCCESS, should have hanged here but somehow the result is a success.")
        }
        CommsOutcome::Full => {}
        CommsOutcome::TimeOut => panic!("CHT->ADM TIMEOUT, message could not be recv."),
        CommsOutcome::NonExistent => panic!("CHT->ADM NONEXISTENT, message could not be recv."),
    }

    match cht.receive_from_admiralty() {
        CommsOutcome::Success(_) => {}
        CommsOutcome::Full => panic!("ADM->CHT FULL, message could not be sent."),
        CommsOutcome::TimeOut => panic!("CHT->ADM TIMEOUT, message could not be recv."),
        CommsOutcome::NonExistent => panic!("CHT->ADM NONEXISTENT, message could not be recv."),
    }

    match adm.send_to_cartographer(new_admiralty_to_cartographer()) {
        CommsOutcome::Success(_) => {}
        CommsOutcome::Full => panic!("ADM->CHT FULL, message could not be sent."),
        CommsOutcome::TimeOut => panic!("CHT->ADM TIMEOUT, message could not be recv."),
        CommsOutcome::NonExistent => panic!("CHT->ADM NONEXISTENT, message could not be recv."),
    }
}

/// Tests the communication flow Admiralty -> Ship.
///
/// Verifies that messages sent from the Admiralty to a specific Ship are **CORRECTLY RECEIVED** and match the expected content.
#[test]
fn comms_ships() {
    let (mut adm, ships, _) = generate_all_channel_managers::<DefaultMap>(10, 100);

    adm.send_to_ship(ShipId { 0: 2 }, new_admiralty_to_ship());

    for (shipid, channel) in ships {
        if (shipid == ShipId { 0: 2 }) {
            match channel.receive_from_admiralty() {
                CommsOutcome::Success(rec) => match rec {
                    Some(data) => assert_eq!(new_admiralty_to_ship(), data),
                    None => panic!("ADM->SHP SUCCESS, but message is None."),
                },
                CommsOutcome::Full => panic!("ADM->SHP FULL, message could not be recv."),
                CommsOutcome::TimeOut => panic!("ADM->SHP TIMEOUT, message could not be recv."),
                CommsOutcome::NonExistent => panic!("ADM->SHP NONEXISTENT, message could not be recv."),
            }
        } else {
            match channel.receive_from_admiralty() {
                CommsOutcome::Success(_) => panic!("ADM->SHP SUCCESS, should have failed because ship does not exist."),
                CommsOutcome::Full => panic!("ADM->SHP FULL, message could not be recv."),
                CommsOutcome::TimeOut => {}
                CommsOutcome::NonExistent => panic!("ADM->SHP NONEXISTENT, message could not be recv."),
            }
        }
    }
}

/// Tests the communication flow Admiralty -> Ship.
///
/// Verifies that the Admiralty correctly recieves only the last message sent to a specific Ship, if multiple messages are sent in a row.
#[test]
fn comms_ships_avoid_queues() {
    let (mut adm, ships, _) = generate_all_channel_managers::<DefaultMap>(10, 100);

    let first_msg = ShipToAdmiralty::Submit {
        round: 2,
        token: TurnToken::new(2),
        action: Action::Declare,
        outbox: vec![],
    };

    ships
        .get(&ShipId { 0: 2 })
        .expect("Non existent ShipId")
        .send_to_admiralty(first_msg.clone());

    ships
        .get(&ShipId { 0: 2 })
        .expect("Non existent ShipId")
        .send_to_admiralty(new_ship_to_admiralty());

    match adm.receive_from_ship(ShipId { 0: 2 }) {
        CommsOutcome::Success(rec) => match rec {
            Some(data) => {
                assert_ne!(first_msg, data);
                assert_eq!(new_ship_to_admiralty(), data);
            }
            None => panic!("SHP->ADM SUCCESS, but message is None."),
        },
        CommsOutcome::Full => panic!("SHP->ADM FULL, message could not be recv."),
        CommsOutcome::TimeOut => panic!("SHP->ADM TIMEOUT, message could not be recv."),
        CommsOutcome::NonExistent => panic!("SHP->ADM NONEXISTENT, message could not be recv."),
    }
}

/// Tests the communication flow Admiralty -> Ship.
///
/// Verifies that messages sent from the Admiralty to all ships trough broadcast are **CORRECTLY RECEIVED** and match the expected content.
///
/// Also checks that broadcasting an uncloneable message does not panic and is handled gracefully.
#[test]
fn comms_ships_broadcast() {
    let (mut adm, ships, _) = generate_all_channel_managers::<DefaultMap>(10, 100);

    adm.broadcast_to_ship(new_admiralty_to_ship());

    for (_, channel) in ships.iter() {
        match channel.receive_from_admiralty() {
            CommsOutcome::Success(rec) => match rec {
                Some(data) => assert_eq!(new_admiralty_to_ship(), data),
                None => panic!("ADM->SHP SUCCESS, but message is None."),
            },
            CommsOutcome::Full => panic!("ADM->SHP FULL, message could not be recv."),
            CommsOutcome::TimeOut => panic!("ADM->SHP TIMEOUT, message could not be recv."),
            CommsOutcome::NonExistent => panic!("ADM->SHP NONEXISTENT, message could not be recv."),
        }
    }

    adm.broadcast_to_ship(new_admiralty_to_ship_unclonable());

    for (_, channel) in ships.iter() {
        match channel.receive_from_admiralty() {
            CommsOutcome::Success(_) => panic!("ADM->SHP SUCCESS, should have failed because message is unclonable."),
            CommsOutcome::Full => panic!("ADM->SHP FULL, message could not be recv."),
            CommsOutcome::TimeOut => {}
            CommsOutcome::NonExistent => panic!("ADM->SHP NONEXISTENT, message could not be recv."),
        }
    }
}

/// Tests the communication flow Admiralty -> Ship.
///
/// Verifies that messages sent from the Admiralty to a specific **NON-EXISTENT** Ship are handled gracefully.
#[test]
fn comms_ship_not_exists() {
    #[allow(unused_variables)]
    let (mut adm, shp, _) = generate_all_channel_managers::<DefaultMap>(10, 100);

    match adm.send_to_ship(ShipId { 0: 10 }, new_admiralty_to_ship()) {
        CommsOutcome::Success(_) => panic!("ADM->SHP SUCCESS, should have failed because ship does not exist."),
        CommsOutcome::Full => panic!("ADM->SHP FULL, message could not be recv."),
        CommsOutcome::TimeOut => panic!("ADM->SHP TIMEOUT, message could not be recv."),
        CommsOutcome::NonExistent => {}
    }
    match adm.receive_from_ship(ShipId { 0: 10 }) {
        CommsOutcome::Success(_) => panic!("ADM->SHP SUCCESS, should have failed because ship does not exist."),
        CommsOutcome::Full => panic!("ADM->SHP FULL, message could not be recv."),
        CommsOutcome::TimeOut => panic!("ADM->SHP TIMEOUT, message could not be recv."),
        CommsOutcome::NonExistent => {}
    }
}

/// Tests the communication flow Admiralty -> Ship.
///
/// Verifies that messages sent from the Admiralty to a specific **DISCONNECTED** Ship are handled gracefully.
#[test]
fn comms_ship_disconnected() {
    let (mut adm, _, _) = generate_all_channel_managers::<DefaultMap>(10, 100);

    match adm.send_to_ship(ShipId { 0: 0 }, new_admiralty_to_ship()) {
        CommsOutcome::Success(_) => panic!("ADM->SHP SUCCESS, should have failed because ship does not exist."),
        CommsOutcome::Full => panic!("ADM->SHP FULL, message could not be recv."),
        CommsOutcome::TimeOut => panic!("ADM->SHP TIMEOUT, message could not be recv."),
        CommsOutcome::NonExistent => {}
    }
    match adm.receive_from_ship(ShipId { 0: 1 }) {
        CommsOutcome::Success(_) => panic!("ADM->SHP SUCCESS, should have failed because ship does not exist."),
        CommsOutcome::Full => panic!("ADM->SHP FULL, message could not be recv."),
        CommsOutcome::TimeOut => panic!("ADM->SHP TIMEOUT, message could not be recv."),
        CommsOutcome::NonExistent => {}
    }
}

/// Tests the communication flow Admiralty -> Ship.
///
/// Verifies that the Admiralty correctly handles a Ship **HANGING OR NOT RESPONDING**
#[test]
fn comms_ship_hangs() {
    #[allow(unused_variables)]
    let (mut adm, shp, _) = generate_all_channel_managers::<DefaultMap>(10, 100);

    match adm.receive_from_ship(ShipId { 0: 0 }) {
        CommsOutcome::Success(_) => {
            panic!("CHT->ADM SUCCESS, should have hanged here but somehow the result is a success.")
        }
        CommsOutcome::Full => panic!("CHT->ADM FULL, message could not be recv."),
        CommsOutcome::TimeOut => {}
        CommsOutcome::NonExistent => panic!("CHT->ADM NONEXISTENT, message could not be recv."),
    }
}

/// Tests the communication flow Admiralty -> Ship.
///
/// Verifies that the Admiralty correctly handles a Ship channel being **FULL**
#[test]
fn comms_ship_full() {
    #[allow(unused_variables)]
    let (mut adm, shp, _) = generate_all_channel_managers::<DefaultMap>(1, 100);

    match adm.send_to_ship(ShipId { 0: 0 }, new_admiralty_to_ship()) {
        CommsOutcome::Success(_) => {}
        CommsOutcome::Full => panic!("ADM->SHP FULL, message could not be sent."),
        CommsOutcome::TimeOut => panic!("CHT->ADM TIMEOUT, message could not be recv."),
        CommsOutcome::NonExistent => panic!("CHT->ADM NONEXISTENT, message could not be recv."),
    }

    match adm.send_to_ship(ShipId { 0: 0 }, new_admiralty_to_ship()) {
        CommsOutcome::Success(_) => {
            panic!("CHT->ADM SUCCESS, should have hanged here but somehow the result is a success.")
        }
        CommsOutcome::Full => {}
        CommsOutcome::TimeOut => panic!("CHT->ADM TIMEOUT, message could not be recv."),
        CommsOutcome::NonExistent => panic!("CHT->ADM NONEXISTENT, message could not be recv."),
    }

    match shp
        .get(&ShipId { 0: 0 })
        .expect("Non existent ShipId")
        .receive_from_admiralty()
    {
        CommsOutcome::Success(_) => {}
        CommsOutcome::Full => panic!("ADM->SHP FULL, message could not be recv."),
        CommsOutcome::TimeOut => panic!("CHT->ADM TIMEOUT, message could not be recv."),
        CommsOutcome::NonExistent => panic!("CHT->ADM NONEXISTENT, message could not be recv."),
    }

    match adm.send_to_ship(ShipId { 0: 0 }, new_admiralty_to_ship()) {
        CommsOutcome::Success(_) => {}
        CommsOutcome::Full => panic!("ADM->SHP FULL, message could not be sent."),
        CommsOutcome::TimeOut => panic!("CHT->ADM TIMEOUT, message could not be recv."),
        CommsOutcome::NonExistent => panic!("CHT->ADM NONEXISTENT, message could not be recv."),
    }
}
