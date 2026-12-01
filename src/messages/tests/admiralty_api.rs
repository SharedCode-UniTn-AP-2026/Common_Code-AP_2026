use ap_2026_common_code_messages::harness_prelude::*;
use geometry::{Cell, DefaultMap};
use shared::{ShipId, TurnMode};

#[test]
fn comms_cartographer() {
    let ship_ids = ShipId::ALL;
    let mut chn_generator = ChannelGenerator::<DefaultMap>::generate_channels(ship_ids.into_iter(), 10, 100);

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
#[should_panic]
fn comms_cartographer_disconnected() {
    let (mut adm, _, _) = generate_all_channel_managers::<DefaultMap>(10, 100);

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

//THIS TEST REQUIRES LITERALLY 10seconds each time it runs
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

#[test]
fn comms_cartographer_full() {
    #[allow(unused_variables)]
    let (mut adm, _, cht) = generate_all_channel_managers::<DefaultMap>(0, 100);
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
    let (mut adm, ships, _) = generate_all_channel_managers::<DefaultMap>(10, 100);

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
    let (mut adm, shp, _) = generate_all_channel_managers::<DefaultMap>(10, 100);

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
    let (mut adm, _, _) = generate_all_channel_managers::<DefaultMap>(10, 100);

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
#[test]
fn comms_ship_full() {
    #[allow(unused_variables)]
    let (mut adm, shp, _) = generate_all_channel_managers::<DefaultMap>(0, 100);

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
