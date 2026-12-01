use ap_2026_common_code_messages::harness_prelude::*;
use geometry::DefaultMap;
use shared::{ShipId, TurnToken};

#[test]
fn comms_admiralty() {
    let (mut adm, ships, _) = generate_all_channel_managers::<DefaultMap>(10, 100);

    for i in 0..6 {
        let msg = ShipToAdmiralty::Submit {
            round: 1,
            token: TurnToken::new(1),
            action: Action::Hold,
            outbox: vec![],
        };

        match ships[i].send_to_admiralty(msg.clone()) {
            CommsOutcome::Success(_) => {}
            CommsOutcome::Full => panic!("SHP->ADM FULL, message could not be sent."),
            CommsOutcome::TimeOut => panic!("SHP->ADM TIMEOUT, message could not be sent."),
            CommsOutcome::NonExistent => panic!("SHP->ADM NONEXISTENT, message could not be sent."),
        }
        match adm.receive_from_ship(ShipId { 0: i as u8 }) {
            CommsOutcome::Success(rec) => match rec {
                Some(data) => assert_eq!(msg, data),
                None => panic!("SHP->ADM SUCCESS, but message is None."),
            },
            CommsOutcome::Full => panic!("SHP->ADM FULL, message could not be recv."),
            CommsOutcome::TimeOut => panic!("SHP->ADM TIMEOUT, message could not be recv."),
            CommsOutcome::NonExistent => panic!("SHP->ADM NONEXISTENT, message could not be recv."),
        }
    }
}

#[test]
fn comms_admiralty_disconnected() {
    let (_, ships, _) = generate_all_channel_managers::<DefaultMap>(10, 100);

    for i in 0..6 {
        let msg = ShipToAdmiralty::Submit {
            round: 1,
            token: TurnToken::new(1),
            action: Action::Hold,
            outbox: vec![],
        };

        match ships[i].send_to_admiralty(msg.clone()) {
            CommsOutcome::Success(_) => {
                panic!("SHP->ADM SUCCESS, should have failed because admiralty does not exist.")
            }
            CommsOutcome::Full => panic!("SHP->ADM FULL, message could not be sent."),
            CommsOutcome::TimeOut => panic!("SHP->ADM TIMEOUT, message could not be sent."),
            CommsOutcome::NonExistent => {}
        }
    }
}

#[test]
fn comms_admiralty_full() {
    #[allow(unused_variables)]
    let (adm, ships, _) = generate_all_channel_managers::<DefaultMap>(0, 100);

    for i in 0..6 {
        let msg = ShipToAdmiralty::Submit {
            round: 1,
            token: TurnToken::new(1),
            action: Action::Hold,
            outbox: vec![],
        };

        match ships[i].send_to_admiralty(msg.clone()) {
            CommsOutcome::Success(_) => {
                panic!("SHP->ADM SUCCESS, should have failed because admiralty channel is full.")
            }
            CommsOutcome::Full => {}
            CommsOutcome::TimeOut => panic!("SHP->ADM TIMEOUT, message could not be sent."),
            CommsOutcome::NonExistent => panic!("SHP->ADM NONEXISTENT, message could not be sent."),
        }
    }
}

//THIS TEST REQUIRES LITERALLY 10seconds each time it runs
#[test]
fn comms_admiralty_hangs() {
    #[allow(unused_variables)]
    let (adm, ships, _) = generate_all_channel_managers::<DefaultMap>(0, 100);

    for i in 0..6 {
        match ships[i].receive_from_admiralty() {
            CommsOutcome::Success(_) => {
                panic!("SHP->ADM SUCCESS, should have failed because admiralty channel is full.")
            }
            CommsOutcome::Full => panic!("SHP->ADM FULL, message could not be recv."),
            CommsOutcome::TimeOut => {}
            CommsOutcome::NonExistent => panic!("SHP->ADM NONEXISTENT, message could not be recv."),
        }
    }
}
