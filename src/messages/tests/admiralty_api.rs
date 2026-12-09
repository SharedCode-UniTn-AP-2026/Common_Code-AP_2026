mod common;

use std::time::{Duration, Instant};

use ap_2026_common_code_messages::harness_prelude::*;
use common::{round_open, submit};
use geometry::{Cell, DefaultMap};
use shared::{ShipId, TurnMode};

#[test]
fn comms_cartographer() {
    let ship_ids = ShipId::ALL;
    let mut chn_generator = ChannelGenerator::<DefaultMap>::generate_channels(ship_ids.into_iter(), 10);

    let msg = AdmiraltyToCartographer::State {
        round: 1,
        state: TODO,
        events: vec![],
        mode: TurnMode::Sequential,
        letters: vec![],
    };

    let mut adm = AdmiraltyChannelManager::new(&mut chn_generator);
    let cht = CartographerChannelManager::new(&mut chn_generator);

    match adm.send_to_cartographer(msg.clone()) {
        CommsOutcome::Success(_) => {}
        CommsOutcome::Full => panic!("ADM->CHT FULL, message could not be sent."),
        CommsOutcome::TimeOut => panic!("ADM->CHT TIMEOUT, message could not be sent."),
        CommsOutcome::NonExistent => panic!("ADM->CHT NONEXISTENT, message could not be sent."),
    }

    match cht.receive_from_admiralty() {
        CommsOutcome::Success(rec) => match rec {
            Some(data) => assert_eq!(msg, data),
            None => panic!("ADM->CHT SUCCESS, but message is None."),
        },
        CommsOutcome::Full => panic!("ADM->CHT FULL, message could not be recv."),
        CommsOutcome::TimeOut => panic!("ADM->CHT TIMEOUT, message could not be recv."),
        CommsOutcome::NonExistent => panic!("ADM->CHT NONEXISTENT, message could not be recv."),
    }
}

#[test]
fn comms_cartographer_disconnected() {
    let (mut adm, _, _) = generate_all_channel_managers::<DefaultMap>(10);

    let msg = AdmiraltyToCartographer::State {
        round: 1,
        state: TODO,
        events: vec![],
        mode: TurnMode::Sequential,
        letters: vec![],
    };

    match adm.send_to_cartographer(msg.clone()) {
        CommsOutcome::Success(_) => panic!("ADM->CHT SUCCESS, should have failed because cartographer does not exist."),
        CommsOutcome::Full => panic!("ADM->CHT FULL, message could not be sent."),
        CommsOutcome::TimeOut => panic!("ADM->CHT TIMEOUT, message could not be sent."),
        CommsOutcome::NonExistent => {}
    }
}

#[test]
fn comms_cartographer_empty() {
    #[allow(unused_variables)]
    let (mut adm, _, cht) = generate_all_channel_managers::<DefaultMap>(10);

    match adm.try_receive_from_cartographer() {
        CommsOutcome::Success(None) => {}
        CommsOutcome::Success(Some(_)) => panic!("CHT->ADM SUCCESS, but the cartographer sent nothing."),
        CommsOutcome::Full => panic!("CHT->ADM FULL, message could not be recv."),
        CommsOutcome::TimeOut => panic!("CHT->ADM TIMEOUT, try_receive should not wait."),
        CommsOutcome::NonExistent => panic!("CHT->ADM NONEXISTENT, message could not be recv."),
    }
}

#[test]
fn comms_cartographer_gone_while_paused() {
    let (mut adm, _, cht) = generate_all_channel_managers::<DefaultMap>(10);
    drop(cht);

    match adm.wait_for_cartographer() {
        CommsOutcome::NonExistent => {}
        _ => panic!("CHT->ADM should report the disconnected cartographer instead of waiting."),
    }
    match adm.try_receive_from_cartographer() {
        CommsOutcome::NonExistent => {}
        _ => panic!("CHT->ADM should keep reporting the disconnected cartographer."),
    }
}

#[test]
fn comms_cartographer_full() {
    #[allow(unused_variables)]
    let (mut adm, _, cht) = generate_all_channel_managers::<DefaultMap>(0);
    let msg = AdmiraltyToCartographer::State {
        round: 1,
        state: TODO,
        events: vec![],
        mode: TurnMode::Sequential,
        letters: vec![],
    };
    match adm.send_to_cartographer(msg) {
        CommsOutcome::Success(_) => {
            panic!("CHT->ADM SUCCESS, should have hanged here but somehow the result is a success.")
        }
        CommsOutcome::Full => {}
        CommsOutcome::TimeOut => panic!("CHT->ADM TIMEOUT, message could not be recv."),
        CommsOutcome::NonExistent => panic!("CHT->ADM NONEXISTENT, message could not be recv."),
    }
}

#[test]
fn comms_ships() {
    let (mut adm, ships, _) = generate_all_channel_managers::<DefaultMap>(10);

    let msg: AdmiraltyToShip<DefaultMap> = AdmiraltyToShip::GameOver {
        round: 1,
        reason: EndReason::Declared,
        outcome: Some(Outcome::Declared {
            winner: ShipId { 0: 0 },
            treasure: Cell { q: 1, r: 1 },
        }),
    };

    adm.broadcast_to_ship(msg.clone());

    for shipch in ships.iter() {
        match shipch.receive_from_admiralty() {
            CommsOutcome::Success(rec) => match rec {
                Some(data) => assert_eq!(msg, data),
                None => panic!("ADM->SHP SUCCESS, but message is None."),
            },
            CommsOutcome::Full => panic!("ADM->SHP FULL, message could not be recv."),
            CommsOutcome::TimeOut => panic!("ADM->SHP TIMEOUT, message could not be recv."),
            CommsOutcome::NonExistent => panic!("ADM->SHP NONEXISTENT, message could not be recv."),
        }
    }

    adm.send_to_ship(ShipId { 0: 2 }, msg.clone());

    match ships[2].receive_from_admiralty() {
        CommsOutcome::Success(rec) => match rec {
            Some(data) => assert_eq!(msg, data),
            None => panic!("ADM->SHP SUCCESS, but message is None."),
        },
        CommsOutcome::Full => panic!("ADM->SHP FULL, message could not be recv."),
        CommsOutcome::TimeOut => panic!("ADM->SHP TIMEOUT, message could not be recv."),
        CommsOutcome::NonExistent => panic!("ADM->SHP NONEXISTENT, message could not be recv."),
    };
}

#[test]
fn comms_ship_not_exists() {
    #[allow(unused_variables)]
    let (mut adm, shp, _) = generate_all_channel_managers::<DefaultMap>(10);

    let msg: AdmiraltyToShip<DefaultMap> = AdmiraltyToShip::GameOver {
        round: 1,
        reason: EndReason::Declared,
        outcome: Some(Outcome::Declared {
            winner: ShipId { 0: 0 },
            treasure: Cell { q: 1, r: 1 },
        }),
    };
    match adm.send_to_ship(ShipId { 0: 10 }, msg.clone()) {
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

#[test]
fn comms_ship_disconnected() {
    let (mut adm, _, _) = generate_all_channel_managers::<DefaultMap>(10);

    let msg: AdmiraltyToShip<DefaultMap> = AdmiraltyToShip::GameOver {
        round: 1,
        reason: EndReason::Declared,
        outcome: Some(Outcome::Declared {
            winner: ShipId { 0: 0 },
            treasure: Cell { q: 1, r: 1 },
        }),
    };

    match adm.send_to_ship(ShipId { 0: 0 }, msg.clone()) {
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

#[test]
fn comms_ship_hangs() {
    #[allow(unused_variables)]
    let (mut adm, shp, _) = generate_all_channel_managers::<DefaultMap>(10);
    adm.send_to_ship(ShipId { 0: 0 }, round_open(1, 50));
    let start = Instant::now();

    match adm.receive_from_ship(ShipId { 0: 0 }) {
        CommsOutcome::Success(_) => {
            panic!("CHT->ADM SUCCESS, should have hanged here but somehow the result is a success.")
        }
        CommsOutcome::Full => panic!("CHT->ADM FULL, message could not be recv."),
        CommsOutcome::TimeOut => {}
        CommsOutcome::NonExistent => panic!("CHT->ADM NONEXISTENT, message could not be recv."),
    }
    assert!(start.elapsed() >= Duration::from_millis(50));
}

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
    shp[0].send_to_admiralty(submit(1, 1));

    match adm.receive_from_ship(ShipId { 0: 0 }) {
        CommsOutcome::Success(Some(message)) => assert_eq!(message, submit(1, 1)),
        _ => panic!("A submission queued before the receive call is accepted even after the deadline."),
    }
}

#[test]
fn receive_without_round_open() {
    let (mut adm, shp, _) = generate_all_channel_managers::<DefaultMap>(10);
    shp[0].send_to_admiralty(submit(1, 1));

    assert!(matches!(adm.receive_from_ship(ShipId { 0: 0 }), CommsOutcome::TimeOut));
}

#[test]
fn stale_submission_discarded() {
    let (mut adm, shp, _) = generate_all_channel_managers::<DefaultMap>(10);
    shp[0].send_to_admiralty(submit(1, 1));
    adm.send_to_ship(ShipId { 0: 0 }, round_open(2, 1000));
    shp[0].send_to_admiralty(submit(2, 2));

    match adm.receive_from_ship(ShipId { 0: 0 }) {
        CommsOutcome::Success(Some(message)) => assert_eq!(message, submit(2, 2)),
        _ => panic!("The submission for the open round was not received."),
    }
}

#[test]
fn first_submission_counts() {
    let (mut adm, shp, _) = generate_all_channel_managers::<DefaultMap>(10);
    adm.send_to_ship(ShipId { 0: 0 }, round_open(1, 1000));
    shp[0].send_to_admiralty(submit(1, 1));
    shp[0].send_to_admiralty(submit(1, 2));

    match adm.receive_from_ship(ShipId { 0: 0 }) {
        CommsOutcome::Success(Some(message)) => assert_eq!(message, submit(1, 1)),
        _ => panic!("The first submission for the open round was not received."),
    }
    assert!(matches!(adm.receive_from_ship(ShipId { 0: 0 }), CommsOutcome::TimeOut));

    adm.send_to_ship(ShipId { 0: 0 }, round_open(2, 1000));
    shp[0].send_to_admiralty(submit(2, 3));
    match adm.receive_from_ship(ShipId { 0: 0 }) {
        CommsOutcome::Success(Some(message)) => assert_eq!(message, submit(2, 3)),
        _ => panic!("The duplicate submission for round 1 hid the one for round 2."),
    }
}

#[test]
fn comms_ship_full() {
    #[allow(unused_variables)]
    let (mut adm, shp, _) = generate_all_channel_managers::<DefaultMap>(0);

    let msg: AdmiraltyToShip<DefaultMap> = AdmiraltyToShip::GameOver {
        round: 1,
        reason: EndReason::Declared,
        outcome: Some(Outcome::Declared {
            winner: ShipId { 0: 0 },
            treasure: Cell { q: 1, r: 1 },
        }),
    };

    match adm.send_to_ship(ShipId { 0: 0 }, msg.clone()) {
        CommsOutcome::Success(_) => {
            panic!("CHT->ADM SUCCESS, should have hanged here but somehow the result is a success.")
        }
        CommsOutcome::Full => {}
        CommsOutcome::TimeOut => panic!("CHT->ADM TIMEOUT, message could not be recv."),
        CommsOutcome::NonExistent => panic!("CHT->ADM NONEXISTENT, message could not be recv."),
    }
}
