use std::thread;

use ap_2026_common_code_messages::harness_prelude::*;
mod common;
use geometry::DefaultMap;
use shared::ShipId;

use crate::common::{assert_send, new_admiralty_to_cartographer, new_admiralty_to_ship, new_cartographer_to_admiralty, new_ship_to_admiralty};

#[test]
fn assert_thread_safety() {
    assert_send::<AdmiraltyToCartographer>();
    assert_send::<CartographerToAdmiralty>();
    assert_send::<ShipToAdmiralty>();
    assert_send::<AdmiraltyToShip<DefaultMap>>();
}

/// Test that simulates a multithreaded comunication between the Admiralty and all Ships.
///
/// Verifies that messages sent from the Admiralty to the Ships are **CORRECTLY RECIEVED** and match the expected content.
#[test]
fn simulate_multithreaded_communication_ship() {
    let (mut adm, ships, _) = generate_all_channel_managers::<DefaultMap>(10, 100);

    let mut threads = vec![];

    for (_, channel) in ships.into_iter() {
        let ship_thread = thread::spawn(move || {
            match channel.send_to_admiralty(new_ship_to_admiralty()) {
                CommsOutcome::Success(_) => {}
                CommsOutcome::Full => panic!("SHP->ADM FULL, message could not be sent."),
                CommsOutcome::TimeOut => panic!("SHP->ADM TIMEOUT, message could not be sent."),
                CommsOutcome::NonExistent => panic!("SHP->ADM NONEXISTENT, message could not be sent."),
            };
            let mut flag = 0;
            while flag < 5 {
                match channel.receive_from_admiralty() {
                    CommsOutcome::Success(rec) => match rec {
                        Some(data) => {
                            assert_eq!(new_admiralty_to_ship(), data);
                            return;
                        }
                        None => panic!("ADM->SHP SUCCESS, but message is None."),
                    },
                    CommsOutcome::Full => panic!("ADM->SHP FULL, message could not be recv."),
                    CommsOutcome::TimeOut => {
                        flag += 1;
                    }
                    CommsOutcome::NonExistent => panic!("ADM->SHP NONEXISTENT, message could not be recv."),
                }
            }
            panic!("No message received from ADM after 5 attempts.");
        });

        threads.push(ship_thread);
    }

    for shipid in ShipId::ALL.into_iter() {
        match adm.send_to_ship(shipid, new_admiralty_to_ship()) {
            CommsOutcome::Success(_) => {}
            CommsOutcome::Full => panic!("ADM->SHP FULL, message could not be sent."),
            CommsOutcome::TimeOut => panic!("ADM->SHP TIMEOUT, message could not be sent."),
            CommsOutcome::NonExistent => panic!("ADM->SHP NONEXISTENT, message could not be sent."),
        }
        match adm.receive_from_ship(shipid) {
            CommsOutcome::Success(rec) => match rec {
                Some(data) => assert_eq!(new_ship_to_admiralty(), data),
                None => panic!("SHP->ADM SUCCESS, but message is None."),
            },
            CommsOutcome::Full => panic!("SHP->ADM FULL, message could not be recv."),
            CommsOutcome::TimeOut => panic!("SHP->ADM TIMEOUT, message could not be recv."),
            CommsOutcome::NonExistent => panic!("SHP->ADM NONEXISTENT, message could not be recv."),
        }
    }

    for thread in threads {
        thread.join().unwrap();
    }
}


/// Tests that simulates a multithreaded comunication between the Cartographer and the Admiralty.
///
/// Verifies that messages sent from the Cartographer to the Admiralty are **CORRECTLY RECIEVED** and match the expected content.
#[test]
fn simulate_multithreaded_communication_cartographer() {
    let (mut adm, _, cht) = generate_all_channel_managers::<DefaultMap>(10, 100);

    let cartographer_thread = thread::spawn(move || {
        match cht.send_to_admiralty(new_cartographer_to_admiralty()) {
            CommsOutcome::Success(_) => {}
            CommsOutcome::Full => panic!("CHT->ADM FULL, message could not be sent."),
            CommsOutcome::TimeOut => panic!("CHT->ADM TIMEOUT, message could not be sent."),
            CommsOutcome::NonExistent => panic!("CHT->ADM NONEXISTENT, message could not be sent."),
        }
        let mut flag = 0;
        while flag < 5 {
            match cht.receive_from_admiralty() {
                CommsOutcome::Success(rec) => match rec {
                    Some(data) => {
                        assert_eq!(new_admiralty_to_cartographer(), data);
                        return;
                    }
                    None => panic!("ADM->CHT SUCCESS, but message is None."),
                },
                CommsOutcome::Full => panic!("ADM->CHT FULL, message could not be recv."),
                CommsOutcome::TimeOut => {
                    flag += 1;
                }
                CommsOutcome::NonExistent => panic!("ADM->CHT NONEXISTENT, message could not be recv."),
            }
        }
        panic!("No message received from ADM after 5 attempts.");
    });

    match adm.send_to_cartographer(new_admiralty_to_cartographer()) {
        CommsOutcome::Success(_) => {}
        CommsOutcome::Full => panic!("ADM->CHT FULL, message could not be sent."),
        CommsOutcome::TimeOut => panic!("ADM->CHT TIMEOUT, message could not be sent."),
        CommsOutcome::NonExistent => panic!("ADM->CHT NONEXISTENT, message could not be sent."),
    }
    match adm.receive_from_cartographer() {
        CommsOutcome::Success(rec) => match rec {
            Some(data) => assert_eq!(new_cartographer_to_admiralty(), data),
            None => panic!("CHT->ADM SUCCESS, but message is None."),
        },
        CommsOutcome::Full => panic!("CHT->ADM FULL, message could not be recv."),
        CommsOutcome::TimeOut => panic!("CHT->ADM TIMEOUT, message could not be recv."),
        CommsOutcome::NonExistent => panic!("CHT->ADM NONEXISTENT, message could not be recv."),
    }

    cartographer_thread.join().unwrap();
}