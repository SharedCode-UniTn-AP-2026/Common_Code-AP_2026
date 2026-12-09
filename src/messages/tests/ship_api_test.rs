use ap_2026_common_code_messages::harness_prelude::*;
use geometry::DefaultMap;
mod common;
use common::new_ship_to_admiralty;

/// Tests the communication flow Ship -> Admiralty.
///
/// Verifies that messages sent from the Ship to the Admiralty are **CORRECTLY RECIEVED** and match the expected content.
#[test]
fn comms_admiralty() {
    let (mut adm, ships, _) = generate_all_channel_managers::<DefaultMap>(10, 100);

    for (shipid, channel) in ships.iter() {
        match channel.send_to_admiralty(new_ship_to_admiralty()) {
            CommsOutcome::Success(_) => {}
            CommsOutcome::Full => panic!("SHP->ADM FULL, message could not be sent."),
            CommsOutcome::TimeOut => panic!("SHP->ADM TIMEOUT, message could not be sent."),
            CommsOutcome::NonExistent => panic!("SHP->ADM NONEXISTENT, message could not be sent."),
        }
        match adm.receive_from_ship(*shipid) {
            CommsOutcome::Success(rec) => match rec {
                Some(data) => assert_eq!(new_ship_to_admiralty(), data),
                None => panic!("SHP->ADM SUCCESS, but message is None."),
            },
            CommsOutcome::Full => panic!("SHP->ADM FULL, message could not be recv."),
            CommsOutcome::TimeOut => panic!("SHP->ADM TIMEOUT, message could not be recv."),
            CommsOutcome::NonExistent => panic!("SHP->ADM NONEXISTENT, message could not be recv."),
        }
    }
}

/// Tests the communication flow Ship -> Admiralty.
///
/// Verifies that the Ship correctly panics if the Admiralty results **DISCONNECTED OR NON-EXISTENT**
#[test]
fn comms_admiralty_disconnected() {
    let (_, ships, _) = generate_all_channel_managers::<DefaultMap>(10, 100);

    for (_, channel) in ships.iter() {
        match channel.send_to_admiralty(new_ship_to_admiralty()) {
            CommsOutcome::Success(_) => {
                panic!("SHP->ADM SUCCESS, should have failed because admiralty does not exist.")
            }
            CommsOutcome::Full => panic!("SHP->ADM FULL, message could not be sent."),
            CommsOutcome::TimeOut => panic!("SHP->ADM TIMEOUT, message could not be sent."),
            CommsOutcome::NonExistent => {}
        }
    }
}

/// Tests the communication flow Ship -> Admiralty.
///
/// Verifies that the Ship correctly handles the Admiralty channel being **FULL**.
#[test]
fn comms_admiralty_full() {
    #[allow(unused_variables)]
    let (mut adm, ships, _) = generate_all_channel_managers::<DefaultMap>(1, 100);

    for (_, channel) in ships.iter() {
        match channel.send_to_admiralty(new_ship_to_admiralty()) {
            CommsOutcome::Success(_) => {}
            CommsOutcome::Full => panic!("SHP->ADM FULL, message could not be sent."),
            CommsOutcome::TimeOut => panic!("SHP->ADM TIMEOUT, message could not be sent."),
            CommsOutcome::NonExistent => panic!("SHP->ADM NONEXISTENT, message could not be sent."),
        }
    }

    for (_, channel) in ships.iter() {
        match channel.send_to_admiralty(new_ship_to_admiralty()) {
            CommsOutcome::Success(_) => {
                panic!("SHP->ADM SUCCESS, should have failed because admiralty channel is full.")
            }
            CommsOutcome::Full => {}
            CommsOutcome::TimeOut => panic!("SHP->ADM TIMEOUT, message could not be sent."),
            CommsOutcome::NonExistent => panic!("SHP->ADM NONEXISTENT, message could not be sent."),
        }
    }

    for (shipid, _) in ships.iter() {
        match adm.receive_from_ship(*shipid) {
            CommsOutcome::Success(_) => {}
            CommsOutcome::Full => panic!("SHP->ADM FULL, message could not be recv."),
            CommsOutcome::TimeOut => panic!("SHP->ADM TIMEOUT, message could not be recv."),
            CommsOutcome::NonExistent => panic!("SHP->ADM NONEXISTENT, message could not be recv."),
        }
    }

    for (_, channel) in ships.iter() {
        match channel.send_to_admiralty(new_ship_to_admiralty()) {
            CommsOutcome::Success(_) => {}
            CommsOutcome::Full => panic!("SHP->ADM FULL, message could not be sent."),
            CommsOutcome::TimeOut => panic!("SHP->ADM TIMEOUT, message could not be sent."),
            CommsOutcome::NonExistent => panic!("SHP->ADM NONEXISTENT, message could not be sent."),
        }
    }
}

/// Tests the communication flow Ship -> Admiralty.
///
/// Verifies that the Ship correctly handles the Admiralty channel **HANGING OR NOT RESPONDING**.
#[test]
fn comms_admiralty_hangs() {
    #[allow(unused_variables)]
    let (adm, ships, _) = generate_all_channel_managers::<DefaultMap>(10, 100);

    for (_, channel) in ships.iter() {
        match channel.receive_from_admiralty() {
            CommsOutcome::Success(_) => {
                panic!("SHP->ADM SUCCESS, should have hanged here but somehow the result is a success.")
            }
            CommsOutcome::Full => panic!("SHP->ADM FULL, message could not be sent."),
            CommsOutcome::TimeOut => {}
            CommsOutcome::NonExistent => panic!("SHP->ADM NONEXISTENT, message could not be sent."),
        }
    }
}
