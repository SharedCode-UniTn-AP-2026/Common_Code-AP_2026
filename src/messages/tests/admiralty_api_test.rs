use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use ap_2026_common_code_messages::harness_prelude::*;
mod common;
use common::{new_admiralty_to_cartographer, new_admiralty_to_ship};
use geometry::DefaultMap;
use shared::ShipId;

use crate::common::{new_cartographer_to_admiralty, round_open, submit};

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
fn comms_cartographer_empty() {
    #[allow(unused_variables)]
    let (mut adm, _, cht) = generate_all_channel_managers::<DefaultMap>(10);

    match adm.try_receive_from_cartographer() {
        CommsOutcome::Success(None) => {}
        CommsOutcome::Success(Some(_)) => {
            panic!("CHT->ADM SUCCESS, should have hanged here but somehow the result is a success.")
        }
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

    adm.send_to_ship(ShipId(0), new_admiralty_to_ship());

    match ships
        .get(&ShipId(0))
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
/// Verifies that messages sent from the Admiralty to a specific **NON-EXISTENT** Ship are handled gracefully.
#[test]
fn comms_ship_not_exists() {
    #[allow(unused_variables)]
    let (mut adm, shp, _) = generate_all_channel_managers::<DefaultMap>(10);

    match adm.send_to_ship(ShipId(10), new_admiralty_to_ship()) {
        CommsOutcome::Success(_) => panic!("ADM->SHP SUCCESS, should have failed because ship does not exist."),
        CommsOutcome::Full => panic!("ADM->SHP FULL, message could not be recv."),
        CommsOutcome::TimeOut => panic!("ADM->SHP TIMEOUT, message could not be recv."),
        CommsOutcome::NonExistent => {}
    }
    match adm.receive_from_ship(ShipId(10)) {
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

    match adm.send_to_ship(ShipId(0), new_admiralty_to_ship()) {
        CommsOutcome::Success(_) => panic!("ADM->SHP SUCCESS, should have failed because ship does not exist."),
        CommsOutcome::Full => panic!("ADM->SHP FULL, message could not be recv."),
        CommsOutcome::TimeOut => panic!("ADM->SHP TIMEOUT, message could not be recv."),
        CommsOutcome::NonExistent => {}
    }
    match adm.receive_from_ship(ShipId(1)) {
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

    match adm.receive_from_ship(ShipId(0)) {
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

    match adm.send_to_ship(ShipId(0), new_admiralty_to_ship()) {
        CommsOutcome::Success(_) => {}
        CommsOutcome::Full => panic!("ADM->SHP FULL, message could not be sent."),
        CommsOutcome::TimeOut => panic!("CHT->ADM TIMEOUT, message could not be recv."),
        CommsOutcome::NonExistent => panic!("CHT->ADM NONEXISTENT, message could not be recv."),
    }

    match adm.send_to_ship(ShipId(0), new_admiralty_to_ship()) {
        CommsOutcome::Success(_) => {
            panic!("CHT->ADM SUCCESS, should have hanged here but somehow the result is a success.")
        }
        CommsOutcome::Full => {}
        CommsOutcome::TimeOut => panic!("CHT->ADM TIMEOUT, message could not be recv."),
        CommsOutcome::NonExistent => panic!("CHT->ADM NONEXISTENT, message could not be recv."),
    }

    match shp
        .get(&ShipId(0))
        .expect("Non existent ShipId")
        .receive_from_admiralty()
    {
        CommsOutcome::Success(_) => {}
        CommsOutcome::Full => panic!("ADM->SHP FULL, message could not be recv."),
        CommsOutcome::TimeOut => panic!("CHT->ADM TIMEOUT, message could not be recv."),
        CommsOutcome::NonExistent => panic!("CHT->ADM NONEXISTENT, message could not be recv."),
    }

    match adm.send_to_ship(ShipId(0), new_admiralty_to_ship()) {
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
fn submission_sent_after_deadline_discarded() {
    let (mut adm, shp, _) = generate_all_channel_managers::<DefaultMap>(10);

    adm.send_to_ship(ShipId(0), round_open(1, 100));
    std::thread::sleep(Duration::from_millis(150));

    shp.get(&ShipId(0))
        .expect("ShipId non existent")
        .send_to_admiralty(submit(1, 1));

    assert!(matches!(adm.receive_from_ship(ShipId(0)), CommsOutcome::TimeOut));
}

#[test]
fn submission_sent_in_time_accepted_when_read_late() {
    let (mut adm, shp, _) = generate_all_channel_managers::<DefaultMap>(10);

    adm.send_to_ship(ShipId(0), round_open(1, 100));
    shp.get(&ShipId(0))
        .expect("ShipId non existent")
        .send_to_admiralty(submit(1, 1));
    std::thread::sleep(Duration::from_millis(150));

    match adm.receive_from_ship(ShipId(0)) {
        CommsOutcome::Success(Some(message)) => assert_eq!(message, submit(1, 1)),
        _ => panic!("A submission sent before the deadline was not accepted."),
    }
}

#[test]
fn late_submission_after_pause_discarded_by_both_receives() {
    let (mut adm, shp, _cht) = generate_all_channel_managers::<DefaultMap>(10);
    let ship_channel = shp.get(&ShipId(0)).expect("ShipId non existent");

    adm.send_to_ship(ShipId(0), round_open(1, 100));
    std::thread::sleep(Duration::from_millis(150));
    ship_channel.send_to_admiralty(submit(1, 1));
    assert!(matches!(
        adm.receive_from_ship_or_cartographer(ShipId(0)),
        CommsOutcome::TimeOut
    ));

    adm.send_to_ship(ShipId(0), round_open(2, 100));
    ship_channel.send_to_admiralty(submit(2, 2));
    std::thread::sleep(Duration::from_millis(150));
    assert!(matches!(
        adm.receive_from_ship_or_cartographer(ShipId(0)),
        CommsOutcome::Success(Some(ShipOrCartographer::Ship(_)))
    ));
}

#[test]
fn receive_without_round_open() {
    let (mut adm, shp, _) = generate_all_channel_managers::<DefaultMap>(10);
    shp.get(&ShipId(0))
        .expect("ShipId non existent")
        .send_to_admiralty(submit(1, 1));

    assert!(matches!(adm.receive_from_ship(ShipId(0)), CommsOutcome::TimeOut));
}

#[test]
fn stale_submission_discarded() {
    let (mut adm, shp, _) = generate_all_channel_managers::<DefaultMap>(10);
    shp.get(&ShipId(0))
        .expect("ShipId non existent")
        .send_to_admiralty(submit(1, 1));
    adm.send_to_ship(ShipId(0), round_open(2, 1000));
    shp.get(&ShipId(0))
        .expect("ShipId non existent")
        .send_to_admiralty(submit(2, 2));

    match adm.receive_from_ship(ShipId(0)) {
        CommsOutcome::Success(Some(message)) => assert_eq!(message, submit(2, 2)),
        _ => panic!("The submission for the open round was not received."),
    }
}

#[test]
fn first_submission_counts() {
    let (mut adm, shp, _) = generate_all_channel_managers::<DefaultMap>(10);

    adm.send_to_ship(ShipId(0), round_open(1, 1000));
    shp.get(&ShipId(0))
        .expect("ShipId non existent")
        .send_to_admiralty(submit(1, 1));
    shp.get(&ShipId(0))
        .expect("ShipId non existent")
        .send_to_admiralty(submit(1, 2));

    match adm.receive_from_ship(ShipId(0)) {
        CommsOutcome::Success(Some(message)) => assert_eq!(message, submit(1, 1)),
        _ => panic!("The first submission for the open round was not received."),
    }
    assert!(matches!(adm.receive_from_ship(ShipId(0)), CommsOutcome::TimeOut));

    adm.send_to_ship(ShipId(0), round_open(2, 1000));
    shp.get(&ShipId(0))
        .expect("ShipId non existent")
        .send_to_admiralty(submit(2, 3));
    match adm.receive_from_ship(ShipId(0)) {
        CommsOutcome::Success(Some(message)) => assert_eq!(message, submit(2, 3)),
        _ => panic!("The duplicate submission for round 1 hid the one for round 2."),
    }
}

#[test]
fn flooding_ship_does_not_delay_the_timeout() {
    let mut generator = ChannelGenerator::<DefaultMap>::generate_channels(ShipId::ALL.into_iter(), 10);
    let mut adm = AdmiraltyChannelManager::new(&mut generator);
    let endpoint = generator.get_ship_endpoint(ShipId(0));
    adm.send_to_ship(ShipId(0), round_open(2, 100));
    let stop = AtomicBool::new(false);

    let (outcome, elapsed) = std::thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                let started = Instant::now();
                while !stop.load(Ordering::Relaxed) && started.elapsed() < Duration::from_secs(2) {
                    let _ = endpoint.tx.try_send(SentSubmission::now(submit(1, 1)));
                }
            });
        }
        let start = Instant::now();
        let outcome = adm.receive_from_ship(ShipId(0));
        let elapsed = start.elapsed();
        stop.store(true, Ordering::Relaxed);
        (outcome, elapsed)
    });

    assert!(matches!(outcome, CommsOutcome::TimeOut));
    assert!(elapsed < Duration::from_secs(1));
}

#[test]
fn late_submission_does_not_block_the_next_round() {
    let (mut adm, shp, _) = generate_all_channel_managers::<DefaultMap>(1);
    let ship_channel = shp.get(&ShipId(0)).expect("ShipId non existent");

    assert!(matches!(
        ship_channel.send_to_admiralty(submit(1, 1)),
        CommsOutcome::Success(_)
    ));
    adm.send_to_ship(ShipId(0), round_open(2, 1000));
    assert!(matches!(
        ship_channel.send_to_admiralty(submit(2, 2)),
        CommsOutcome::Success(_)
    ));

    match adm.receive_from_ship(ShipId(0)) {
        CommsOutcome::Success(Some(message)) => assert_eq!(message, submit(2, 2)),
        _ => panic!("The submission for round 2 was not received."),
    }
}

#[test]
fn full_round_open_keeps_the_queued_submission() {
    let (mut adm, shp, _) = generate_all_channel_managers::<DefaultMap>(1);
    let ship_channel = shp.get(&ShipId(0)).expect("ShipId non existent");

    assert!(matches!(
        adm.send_to_ship(ShipId(0), round_open(1, 1000)),
        CommsOutcome::Success(_)
    ));
    assert!(matches!(
        ship_channel.send_to_admiralty(submit(1, 1)),
        CommsOutcome::Success(_)
    ));
    assert!(matches!(
        adm.send_to_ship(ShipId(0), round_open(2, 1000)),
        CommsOutcome::Full
    ));

    match adm.receive_from_ship(ShipId(0)) {
        CommsOutcome::Success(Some(message)) => assert_eq!(message, submit(1, 1)),
        _ => panic!("The queued submission was lost when the RoundOpen returned Full."),
    }
}

#[test]
fn wrong_round_submission_discarded_while_waiting() {
    let (mut adm, shp, _) = generate_all_channel_managers::<DefaultMap>(10);
    let ship_channel = shp.get(&ShipId(0)).expect("ShipId non existent");

    adm.send_to_ship(ShipId(0), round_open(2, 1000));
    ship_channel.send_to_admiralty(submit(1, 1));
    ship_channel.send_to_admiralty(submit(2, 2));

    match adm.receive_from_ship(ShipId(0)) {
        CommsOutcome::Success(Some(message)) => assert_eq!(message, submit(2, 2)),
        _ => panic!("The submission for the open round was not received."),
    }
}

#[test]
fn command_interrupts_the_wait_and_keeps_the_round_open() {
    let (mut adm, shp, cht) = generate_all_channel_managers::<DefaultMap>(10);
    let ship_channel = shp.get(&ShipId(0)).expect("ShipId non existent");
    let expire_turn = CartographerToAdmiralty::ExpireTurn { ship: ShipId(1) };
    adm.send_to_ship(ShipId(0), round_open(1, 5000));

    let start = Instant::now();
    let outcome = std::thread::scope(|scope| {
        scope.spawn(|| {
            std::thread::sleep(Duration::from_millis(50));
            cht.send_to_admiralty(expire_turn.clone());
        });
        adm.receive_from_ship_or_cartographer(ShipId(0))
    });
    assert!(start.elapsed() < Duration::from_secs(2));
    match outcome {
        CommsOutcome::Success(Some(ShipOrCartographer::Cartographer(command))) => assert_eq!(command, expire_turn),
        _ => panic!("The command did not interrupt the wait."),
    }

    ship_channel.send_to_admiralty(submit(1, 1));
    match adm.receive_from_ship_or_cartographer(ShipId(0)) {
        CommsOutcome::Success(Some(ShipOrCartographer::Ship(message))) => assert_eq!(message, submit(1, 1)),
        _ => panic!("The submission after the command was not received."),
    }
    assert!(matches!(
        adm.receive_from_ship_or_cartographer(ShipId(0)),
        CommsOutcome::TimeOut
    ));
}

#[test]
fn command_does_not_extend_the_deadline() {
    let (mut adm, _shp, cht) = generate_all_channel_managers::<DefaultMap>(10);
    adm.send_to_ship(ShipId(0), round_open(1, 1000));
    let start = Instant::now();

    std::thread::sleep(Duration::from_millis(500));
    cht.send_to_admiralty(new_cartographer_to_admiralty());
    assert!(matches!(
        adm.receive_from_ship_or_cartographer(ShipId(0)),
        CommsOutcome::Success(Some(ShipOrCartographer::Cartographer(_)))
    ));
    assert!(matches!(
        adm.receive_from_ship_or_cartographer(ShipId(0)),
        CommsOutcome::TimeOut
    ));
    assert!(start.elapsed() >= Duration::from_millis(900));
    assert!(start.elapsed() < Duration::from_millis(1400));
}

#[test]
fn submission_wins_over_a_queued_command() {
    for _ in 0..50 {
        let (mut adm, shp, cht) = generate_all_channel_managers::<DefaultMap>(10);
        adm.send_to_ship(ShipId(0), round_open(1, 1000));
        cht.send_to_admiralty(new_cartographer_to_admiralty());
        shp.get(&ShipId(0))
            .expect("ShipId non existent")
            .send_to_admiralty(submit(1, 1));

        assert!(matches!(
            adm.receive_from_ship_or_cartographer(ShipId(0)),
            CommsOutcome::Success(Some(ShipOrCartographer::Ship(_)))
        ));
        assert!(matches!(
            adm.try_receive_from_cartographer(),
            CommsOutcome::Success(Some(_))
        ));
    }
}

#[test]
fn discarded_submission_does_not_hide_a_command() {
    let (mut adm, shp, cht) = generate_all_channel_managers::<DefaultMap>(10);
    let ship_channel = shp.get(&ShipId(0)).expect("ShipId non existent");
    adm.send_to_ship(ShipId(0), round_open(2, 1000));
    ship_channel.send_to_admiralty(submit(1, 1));
    ship_channel.send_to_admiralty(submit(2, 2));
    cht.send_to_admiralty(new_cartographer_to_admiralty());

    assert!(matches!(
        adm.receive_from_ship_or_cartographer(ShipId(0)),
        CommsOutcome::Success(Some(ShipOrCartographer::Cartographer(_)))
    ));
    match adm.receive_from_ship_or_cartographer(ShipId(0)) {
        CommsOutcome::Success(Some(ShipOrCartographer::Ship(message))) => assert_eq!(message, submit(2, 2)),
        _ => panic!("The submission for the open round was not received."),
    }
}

#[test]
fn command_stays_queued_after_the_deadline() {
    let (mut adm, _shp, cht) = generate_all_channel_managers::<DefaultMap>(10);
    adm.send_to_ship(ShipId(0), round_open(1, 10));
    std::thread::sleep(Duration::from_millis(30));
    cht.send_to_admiralty(new_cartographer_to_admiralty());

    assert!(matches!(
        adm.receive_from_ship_or_cartographer(ShipId(0)),
        CommsOutcome::TimeOut
    ));
    assert!(matches!(
        adm.try_receive_from_cartographer(),
        CommsOutcome::Success(Some(_))
    ));
}

#[test]
fn cartographer_disconnection_does_not_end_the_wait() {
    let (mut adm, shp, cht) = generate_all_channel_managers::<DefaultMap>(10);
    let ship_channel = shp.get(&ShipId(0)).expect("ShipId non existent");
    adm.send_to_ship(ShipId(0), round_open(1, 5000));

    let outcome = std::thread::scope(|scope| {
        scope.spawn(move || {
            std::thread::sleep(Duration::from_millis(50));
            drop(cht);
            std::thread::sleep(Duration::from_millis(50));
            ship_channel.send_to_admiralty(submit(1, 1));
        });
        adm.receive_from_ship_or_cartographer(ShipId(0))
    });
    assert!(matches!(
        outcome,
        CommsOutcome::Success(Some(ShipOrCartographer::Ship(_)))
    ));
    assert!(matches!(adm.try_receive_from_cartographer(), CommsOutcome::NonExistent));
}

#[test]
fn disconnected_ship_ends_the_wait_for_both() {
    let (mut adm, shp, _cht) = generate_all_channel_managers::<DefaultMap>(10);
    adm.send_to_ship(ShipId(0), round_open(1, 5000));
    drop(shp);

    let start = Instant::now();
    for _ in 0..2 {
        assert!(matches!(
            adm.receive_from_ship_or_cartographer(ShipId(0)),
            CommsOutcome::NonExistent
        ));
    }
    assert!(start.elapsed() < Duration::from_secs(2));
}

#[test]
fn pause_does_not_use_up_the_deadline() {
    let (mut adm, _shp, cht) = generate_all_channel_managers::<DefaultMap>(10);
    adm.send_to_ship(ShipId(0), round_open(1, 500));
    let opened_at = Instant::now();
    cht.send_to_admiralty(CartographerToAdmiralty::Pause);
    assert!(matches!(
        adm.receive_from_ship_or_cartographer(ShipId(0)),
        CommsOutcome::Success(Some(ShipOrCartographer::Cartographer(CartographerToAdmiralty::Pause)))
    ));

    let paused_at = Instant::now();
    std::thread::sleep(Duration::from_millis(700));
    cht.send_to_admiralty(CartographerToAdmiralty::Resume);
    assert!(matches!(
        adm.wait_receive_from_cartographer(),
        CommsOutcome::Success(Some(CartographerToAdmiralty::Resume))
    ));
    adm.extend_deadlines(paused_at.elapsed());

    cht.send_to_admiralty(new_cartographer_to_admiralty());
    assert!(matches!(
        adm.receive_from_ship_or_cartographer(ShipId(0)),
        CommsOutcome::Success(Some(ShipOrCartographer::Cartographer(_)))
    ));
    assert!(matches!(
        adm.receive_from_ship_or_cartographer(ShipId(0)),
        CommsOutcome::TimeOut
    ));
    assert!(opened_at.elapsed() >= Duration::from_millis(1150));
}

#[test]
fn pause_does_not_reopen_an_expired_round() {
    let (mut adm, _shp, cht) = generate_all_channel_managers::<DefaultMap>(10);
    adm.send_to_ship(ShipId(0), round_open(1, 20));
    std::thread::sleep(Duration::from_millis(200));
    adm.extend_deadlines(Duration::from_millis(100));

    cht.send_to_admiralty(new_cartographer_to_admiralty());
    assert!(matches!(
        adm.receive_from_ship_or_cartographer(ShipId(0)),
        CommsOutcome::TimeOut
    ));
}

#[test]
fn unrepresentable_extension_keeps_the_deadline() {
    let (mut adm, _shp, _cht) = generate_all_channel_managers::<DefaultMap>(10);
    adm.send_to_ship(ShipId(0), round_open(1, 50));
    adm.extend_deadlines(Duration::MAX);

    assert!(matches!(adm.receive_from_ship(ShipId(0)), CommsOutcome::TimeOut));
}
