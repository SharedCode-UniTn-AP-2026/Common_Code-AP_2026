use std::time::{Duration, Instant};

use ap_2026_common_code_messages::harness_prelude::*;
mod common;
use common::{new_admiralty_to_cartographer, new_admiralty_to_ship};
use geometry::DefaultMap;
use shared::ShipId;

use crate::common::{new_admiralty_to_ship_unclonable, new_cartographer_to_admiralty, round_open, submit};

/// Tests the communication flow Admiralty -> Cartographer.
///
/// Verifies that messages sent from the Admiralty to the Cartographer are **CORRECTLY RECIEVED** and match the expected content.
#[test]
fn comms_cartographer() {
    let (mut adm, _, cht) = generate_all_channel_managers::<DefaultMap>(10);
    match adm.send_to_cartographer(new_admiralty_to_cartographer()) {
        CommsOutcome::Success(_) => {}
        CommsOutcome::Full => panic!("ADM->CHT FULL, message could not be sent."),
        CommsOutcome::TimeOut => panic!("ADM->CHT TIMEOUT, message could not be sent."),
        CommsOutcome::NonExistent => panic!("ADM->CHT NONEXISTENT, message could not be sent."),
    }

    match cht.try_receive_from_admiralty() {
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
fn comms_cartographer_disconnected() {
    let (mut adm, _, _) = generate_all_channel_managers::<DefaultMap>(10);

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
    let (mut adm, _, cht) = generate_all_channel_managers::<DefaultMap>(10);

    match adm.try_receive_from_cartographer() {
        CommsOutcome::Success(_) => {
            panic!("CHT->ADM SUCCESS, should have hanged here but somehow the result is a success.")
        }
        CommsOutcome::Full => panic!("CHT->ADM FULL, message could not be recv."),
        CommsOutcome::TimeOut => {}
        CommsOutcome::NonExistent => panic!("CHT->ADM NONEXISTENT, message could not be recv."),
    }

    match cht.send_to_admiralty(new_cartographer_to_admiralty()) {
        CommsOutcome::Success(_) => {}
        CommsOutcome::Full => panic!("CHT->ADM FULL, message could not be sent."),
        CommsOutcome::TimeOut => panic!("CHT->ADM TIMEOUT, message could not be sent."),
        CommsOutcome::NonExistent => panic!("CHT->ADM NONEXISTENT, message could not be sent."),
    }

    match adm.wait_receive_from_cartographer() {
        CommsOutcome::Success(_) => {}
        CommsOutcome::Full => panic!("CHT->ADM FULL, message could not be recv."),
        CommsOutcome::TimeOut => panic!("CHT->ADM TIMEOUT, message could not be recv."),
        CommsOutcome::NonExistent => panic!("CHT->ADM NONEXISTENT, message could not be recv."),
    }
}

#[test]
fn comms_cartographer_gone_while_paused() {
    let (mut adm, _, cht) = generate_all_channel_managers::<DefaultMap>(10);
    drop(cht);

    match adm.wait_receive_from_cartographer() {
        CommsOutcome::NonExistent => {}
        _ => panic!("CHT->ADM should report the disconnected cartographer instead of waiting."),
    }
    match adm.try_receive_from_cartographer() {
        CommsOutcome::NonExistent => {}
        _ => panic!("CHT->ADM should keep reporting the disconnected cartographer."),
    }
}

/// Tests the communication flow Cartographer -> Admiralty.
///
/// Veifies that the Admiralty correctly handles the Cartographer channel being **FULL**
#[test]
fn comms_cartographer_full() {
    #[allow(unused_variables)]
    let (mut adm, _, cht) = generate_all_channel_managers::<DefaultMap>(1);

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

    match cht.try_receive_from_admiralty() {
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
    let (mut adm, ships, _) = generate_all_channel_managers::<DefaultMap>(10);

    adm.send_to_ship(ShipId { 0: 0 }, new_admiralty_to_ship());

    match ships
        .get(&ShipId { 0: 0 })
        .expect("ShipId non existent")
        .receive_from_admiralty()
    {
        CommsOutcome::Success(rec) => match rec {
            Some(data) => assert_eq!(new_admiralty_to_ship(), data),
            None => panic!("ADM->SHP SUCCESS, but message is None."),
        },
        CommsOutcome::Full => panic!("ADM->SHP FULL, message could not be recv."),
        CommsOutcome::TimeOut => panic!("ADM->SHP TIMEOUT, message could not be recv."),
        CommsOutcome::NonExistent => panic!("ADM->SHP NONEXISTENT, message could not be recv."),
    }
}

/// Tests the communication flow Admiralty -> Ship.
///
/// Verifies that messages sent from the Admiralty to all ships trough broadcast are **CORRECTLY RECEIVED** and match the expected content.
///
/// Also checks that broadcasting an uncloneable message does not panic and is handled gracefully.
#[test]
fn comms_ships_broadcast() {
    let (mut adm, ships, _) = generate_all_channel_managers::<DefaultMap>(10);

    match adm.broadcast_to_ship(new_admiralty_to_ship()) {
        CommsOutcome::Success(_) => {}
        CommsOutcome::Full => panic!("ADM->SHP FULL, message could not be sent."),
        CommsOutcome::TimeOut => panic!("ADM->SHP TIMEOUT, message could not be sent."),
        CommsOutcome::NonExistent => panic!("ADM->SHP NONEXISTENT, message could not be sent."),
    }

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

    match adm.broadcast_to_ship(new_admiralty_to_ship_unclonable()) {
        CommsOutcome::Success(_) => panic!("ADM->SHP SUCCESS, should have failed because message is unclonable."),
        CommsOutcome::Full => panic!("ADM->SHP FULL, message could not be sent."),
        CommsOutcome::TimeOut => panic!("ADM->SHP TIMEOUT, message could not be sent."),
        CommsOutcome::NonExistent => {}
    }
}

/// Tests the communication flow Admiralty -> Ship.
///
/// Verifies that messages sent from the Admiralty to a specific **NON-EXISTENT** Ship are handled gracefully.
#[test]
fn comms_ship_not_exists() {
    #[allow(unused_variables)]
    let (mut adm, shp, _) = generate_all_channel_managers::<DefaultMap>(10);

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
    let (mut adm, _, _) = generate_all_channel_managers::<DefaultMap>(10);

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
    let (mut adm, shp, _) = generate_all_channel_managers::<DefaultMap>(10);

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
    let (mut adm, shp, _) = generate_all_channel_managers::<DefaultMap>(1);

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

/// Tests the communication flow Admiralty -> Ship.
///
/// Verifies that the deadline is relayed correctly to every ship.
///
/// Also checks that the test does not take too long to run, by asserting that the total time taken is less than 300ms.
#[test]
fn deadline_shared_by_all_ships() {
    #[allow(unused_variables)]
    let (mut adm, shp, _) = generate_all_channel_managers::<DefaultMap>(10);
    for ship_id in ShipId::ALL {
        adm.send_to_ship(ship_id, round_open(1, 100));
    }
    let start = Instant::now();

    for ship_id in ShipId::ALL {
        assert!(matches!(adm.receive_from_ship(ship_id), CommsOutcome::TimeOut));
    }
    assert!(start.elapsed() < Duration::from_millis(300));
}

#[test]
fn queued_submission_accepted_after_deadline() {
    let (mut adm, shp, _) = generate_all_channel_managers::<DefaultMap>(10);

    adm.send_to_ship(ShipId { 0: 0 }, round_open(1, 100));
    std::thread::sleep(Duration::from_millis(150));

    shp.get(&ShipId { 0: 0 })
        .expect("ShipId non existent")
        .send_to_admiralty(submit(1, 1));

    match adm.receive_from_ship(ShipId { 0: 0 }) {
        CommsOutcome::Success(Some(message)) => assert_eq!(message, submit(1, 1)),
        _ => panic!("A submission queued before the receive call is accepted even after the deadline."),
    }
}

#[test]
fn receive_without_round_open() {
    let (mut adm, shp, _) = generate_all_channel_managers::<DefaultMap>(10);
    shp.get(&ShipId { 0: 0 })
        .expect("ShipId non existent")
        .send_to_admiralty(submit(1, 1));

    assert!(matches!(adm.receive_from_ship(ShipId { 0: 0 }), CommsOutcome::TimeOut));
}

#[test]
fn stale_submission_discarded() {
    let (mut adm, shp, _) = generate_all_channel_managers::<DefaultMap>(10);
    shp.get(&ShipId { 0: 0 })
        .expect("ShipId non existent")
        .send_to_admiralty(submit(1, 1));
    adm.send_to_ship(ShipId { 0: 0 }, round_open(2, 1000));
    shp.get(&ShipId { 0: 0 })
        .expect("ShipId non existent")
        .send_to_admiralty(submit(2, 2));

    match adm.receive_from_ship(ShipId { 0: 0 }) {
        CommsOutcome::Success(Some(message)) => assert_eq!(message, submit(2, 2)),
        _ => panic!("The submission for the open round was not received."),
    }
}

#[test]
fn first_submission_counts() {
    let (mut adm, shp, _) = generate_all_channel_managers::<DefaultMap>(10);

    adm.send_to_ship(ShipId { 0: 0 }, round_open(1, 1000));
    shp.get(&ShipId { 0: 0 })
        .expect("ShipId non existent")
        .send_to_admiralty(submit(1, 1));
    shp.get(&ShipId { 0: 0 })
        .expect("ShipId non existent")
        .send_to_admiralty(submit(1, 2));

    match adm.receive_from_ship(ShipId { 0: 0 }) {
        CommsOutcome::Success(Some(message)) => assert_eq!(message, submit(1, 1)),
        _ => panic!("The first submission for the open round was not received."),
    }
    assert!(matches!(adm.receive_from_ship(ShipId { 0: 0 }), CommsOutcome::TimeOut));

    adm.send_to_ship(ShipId { 0: 0 }, round_open(2, 1000));
    shp.get(&ShipId { 0: 0 })
        .expect("ShipId non existent")
        .send_to_admiralty(submit(2, 3));
    match adm.receive_from_ship(ShipId { 0: 0 }) {
        CommsOutcome::Success(Some(message)) => assert_eq!(message, submit(2, 3)),
        _ => panic!("The duplicate submission for round 1 hid the one for round 2."),
    }
}
