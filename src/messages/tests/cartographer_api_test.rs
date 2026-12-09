use ap_2026_common_code_messages::harness_prelude::*;
use geometry::DefaultMap;
mod common;
use common::new_cartographer_to_admiralty;

/// Tests the communication flow Cartographer -> Admiralty.
///
/// Verifies that messages sent from the Cartographer to the Admiralty are **CORRECTLY RECIEVED** and match the expected content.
#[test]
fn comms_admiralty() {
    let (mut adm, _, cht) = generate_all_channel_managers::<DefaultMap>(10);
    let msg = CartographerToAdmiralty::Pause;

    match cht.send_to_admiralty(new_cartographer_to_admiralty()) {
        CommsOutcome::Success(_) => {}
        CommsOutcome::Full => panic!("CHT->ADM FULL, message could not be sent."),
        CommsOutcome::TimeOut => panic!("CHT->ADM TIMEOUT, message could not be sent."),
        CommsOutcome::NonExistent => panic!("CHT->ADM NONEXISTENT, message could not be sent."),
    }

    match adm.wait_for_cartographer() {
        CommsOutcome::Success(rec) => match rec {
            Some(data) => assert_eq!(new_cartographer_to_admiralty(), data),
            None => panic!("CHT->ADM SUCCESS, but message is None."),
        },
        CommsOutcome::Full => panic!("CHT->ADM FULL, message could not be recv."),
        CommsOutcome::TimeOut => panic!("CHT->ADM TIMEOUT, message could not be recv."),
        CommsOutcome::NonExistent => panic!("CHT->ADM NONEXISTENT, message could not be recv."),
    }
}

/// Tests the communication flow Cartographer -> Admiralty.
///
/// Verifies that the Cartographer correctly panics if the Admiralty results **DISCONNECTED OR NON-EXISTENT**
#[test]
fn comms_admiralty_disconnected() {
    let (_, _, cht) = generate_all_channel_managers::<DefaultMap>(10);
    let msg = CartographerToAdmiralty::Pause;

    match cht.send_to_admiralty(new_cartographer_to_admiralty()) {
        CommsOutcome::Success(_) => {
            panic!("CHT->ADM SUCCESS, should have failed because admiralty does not exist.")
        }
        CommsOutcome::Full => panic!("CHT->ADM FULL, message could not be sent."),
        CommsOutcome::TimeOut => panic!("CHT->ADM TIMEOUT, message could not be sent."),
        CommsOutcome::NonExistent => {}
    }
}

/// Tests the communication flow Cartographer -> Admiralty.
///
/// Verifies that the Cartographer correctly handles the Admiralty channel being **FULL**.
#[test]
fn comms_admiralty_full() {
    #[allow(unused_variables)]
    let (adm, _, cht) = generate_all_channel_managers::<DefaultMap>(0);
    let msg = CartographerToAdmiralty::Pause;

    match cht.send_to_admiralty(new_cartographer_to_admiralty()) {
        CommsOutcome::Success(_) => {}
        CommsOutcome::Full => panic!("CHT->ADM FULL, message could not be sent."),
        CommsOutcome::TimeOut => panic!("CHT->ADM TIMEOUT, message could not be sent."),
        CommsOutcome::NonExistent => panic!("CHT->ADM NONEXISTENT, message could not be sent."),
    }

    match cht.send_to_admiralty(new_cartographer_to_admiralty()) {
        CommsOutcome::Success(_) => {
            panic!("CHT->ADM SUCCESS, should have failed because admiralty channel is full.")
        }
        CommsOutcome::Full => {}
        CommsOutcome::TimeOut => panic!("CHT->ADM TIMEOUT, message could not be sent."),
        CommsOutcome::NonExistent => panic!("CHT->ADM NONEXISTENT, message could not be sent."),
    }

    match adm.receive_from_cartographer() {
        CommsOutcome::Success(_) => {}
        CommsOutcome::Full => panic!("CHT->ADM FULL, message could not be recv."),
        CommsOutcome::TimeOut => panic!("CHT->ADM TIMEOUT, message could not be recv."),
        CommsOutcome::NonExistent => panic!("CHT->ADM NONEXISTENT, message could not be recv."),
    }

    match cht.send_to_admiralty(new_cartographer_to_admiralty()) {
        CommsOutcome::Success(_) => {}
        CommsOutcome::Full => panic!("CHT->ADM FULL, message could not be sent."),
        CommsOutcome::TimeOut => panic!("CHT->ADM TIMEOUT, message could not be sent."),
        CommsOutcome::NonExistent => panic!("CHT->ADM NONEXISTENT, message could not be sent."),
    }
}

/// Tests the communication flow Cartographer -> Admiralty.
///
/// Verifies that the Cartographer correctly handles the Admiralty channel **HANGING OR NOT RESPONDING**.
#[test]
fn comms_admiralty_hangs() {
    #[allow(unused_variables)]
    let (adm, _, cht) = generate_all_channel_managers::<DefaultMap>(10);

    match cht.receive_from_admiralty() {
        CommsOutcome::Success(_) => {
            panic!("ADM->CHT SUCCESS, should have failed because admiralty channel is empty.")
        }
        CommsOutcome::Full => panic!("ADM->CHT FULL, message could not be recv."),
        CommsOutcome::TimeOut => {}
        CommsOutcome::NonExistent => panic!("ADM->CHT NONEXISTENT, message could not be recv."),
    }
}
