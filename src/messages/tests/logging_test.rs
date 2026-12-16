//! Test of the channel managers' logs. It installs the global subscriber, hence a separate file with one test.

use std::io::Write;
use std::sync::{Arc, Mutex};

use ap_2026_common_code_messages::harness_prelude::*;
use geometry::DefaultMap;
use logging::init_with;
use shared::{ShipId, TurnMode};

mod common;
use common::{new_admiralty_to_cartographer, round_open, submit};

#[derive(Clone, Default)]
struct Buffer(Arc<Mutex<Vec<u8>>>);

impl Write for Buffer {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().expect("poisoned lock").extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Raw text of the value of `key` in a JSON line, without quotes.
fn value<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let start = line.find(&format!("\"{key}\":"))? + key.len() + 3;
    let rest = &line[start..];
    if let Some(quoted) = rest.strip_prefix('"') {
        return quoted.split('"').next();
    }
    rest.split([',', '}']).next()
}

/// The lines of `output` for which every `(key, value)` pair holds.
fn lines_with<'a>(output: &'a str, pairs: &[(&str, &str)]) -> Vec<&'a str> {
    output
        .lines()
        .filter(|line| pairs.iter().all(|(key, expected)| value(line, key) == Some(expected)))
        .collect()
}

fn only_line<'a>(output: &'a str, pairs: &[(&str, &str)]) -> &'a str {
    let lines = lines_with(output, pairs);
    assert_eq!(lines.len(), 1, "expected one line for {pairs:?} in: {output}");
    lines[0]
}

fn assert_sent<T>(outcome: &CommsOutcome<T>) {
    assert!(matches!(outcome, CommsOutcome::Success(None)));
}

fn assert_received<T>(outcome: &CommsOutcome<T>) {
    assert!(matches!(outcome, CommsOutcome::Success(Some(_))));
}

fn send_to_a_dropped_cartographer() {
    let (mut admiralty, _ships, cartographer) = generate_all_channel_managers::<DefaultMap>(1);
    drop(cartographer);
    assert!(matches!(
        admiralty.send_to_cartographer(new_admiralty_to_cartographer()),
        CommsOutcome::NonExistent
    ));
}

fn interrupt_a_wait_then_lose_the_cartographer() {
    let (mut admiralty, ships, cartographer) = generate_all_channel_managers::<DefaultMap>(3);
    assert_sent(&admiralty.send_to_ship(ShipId(1), round_open(60, 1000)));
    assert_sent(&cartographer.send_to_admiralty(CartographerToAdmiralty::Step));
    assert_received(&admiralty.receive_from_ship_or_cartographer(ShipId(1)));
    drop(cartographer);
    for round in 60..=61 {
        assert_sent(&admiralty.send_to_ship(ShipId(1), round_open(round, 200)));
        assert!(matches!(
            admiralty.receive_from_ship_or_cartographer(ShipId(1)),
            CommsOutcome::TimeOut
        ));
    }

    assert_sent(&admiralty.send_to_ship(ShipId(2), round_open(62, 20)));
    std::thread::sleep(std::time::Duration::from_millis(50));
    assert_sent(&ships[&ShipId(2)].send_to_admiralty(submit(62, 62)));
    assert!(matches!(admiralty.receive_from_ship(ShipId(2)), CommsOutcome::TimeOut));
}

fn assert_interrupted_wait_logged(output: &str) {
    let late_warning = only_line(output, &[("level", "WARN"), ("round", "62")]);
    assert_eq!(value(late_warning, "target"), Some("admiralty"));
    assert_eq!(
        value(late_warning, "message"),
        Some("Discarded 1 submissions sent after the deadline.")
    );
    let step_received = only_line(output, &[("kind", "Step"), ("dir", "recv")]);
    assert_eq!(value(step_received, "target"), Some("admiralty"));
    only_line(
        output,
        &[
            ("level", "WARN"),
            ("target", "admiralty"),
            ("dir", "recv"),
            (
                "message",
                "Channel to cartographer is disconnected. The game continues without it.",
            ),
        ],
    );
}

#[test]
fn channel_managers_log_messages_and_failures() {
    assert!(
        std::env::var_os("RUST_LOG").is_none(),
        "RUST_LOG is set and takes precedence over the level of this test. Unset it to run the test."
    );
    let buffer = Buffer::default();
    let writer = buffer.clone();
    assert!(init_with("debug", move || writer.clone()).is_ok());

    let (mut admiralty, ships, cartographer) = generate_all_channel_managers::<DefaultMap>(3);

    let ship_two = &ships[&ShipId(2)];
    assert_sent(&admiralty.send_to_ship(ShipId(2), round_open(7, 1000)));
    assert_received(&ship_two.receive_from_admiralty());
    assert_sent(&ship_two.send_to_admiralty(submit(7, 7)));
    assert_received(&admiralty.receive_from_ship(ShipId(2)));

    for round in 30..=32 {
        assert_sent(&admiralty.send_to_ship(ShipId(3), round_open(round, 1000)));
    }
    assert!(matches!(
        admiralty.send_to_ship(ShipId(3), round_open(33, 1000)),
        CommsOutcome::Full
    ));

    let ship_four = &ships[&ShipId(4)];
    assert_sent(&admiralty.send_to_ship(ShipId(4), round_open(42, 1000)));
    for round in 40..=42 {
        assert_sent(&ship_four.send_to_admiralty(submit(round, 42)));
    }
    assert_received(&admiralty.receive_from_ship(ShipId(4)));

    assert_sent(&cartographer.send_to_admiralty(CartographerToAdmiralty::SetMode {
        mode: TurnMode::Simultaneous,
    }));
    assert_sent(&cartographer.send_to_admiralty(CartographerToAdmiralty::ExpireTurn { ship: ShipId(5) }));
    assert_received(&admiralty.try_receive_from_cartographer());
    assert_received(&admiralty.try_receive_from_cartographer());

    drop(admiralty);
    assert!(matches!(
        cartographer.wait_receive_from_admiralty(),
        CommsOutcome::NonExistent
    ));

    send_to_a_dropped_cartographer();
    interrupt_a_wait_then_lose_the_cartographer();

    let output = String::from_utf8(buffer.0.lock().expect("poisoned lock").clone()).expect("logs are UTF-8");

    let round_open_sent = only_line(&output, &[("kind", "RoundOpen"), ("round", "7"), ("dir", "send")]);
    assert_eq!(value(round_open_sent, "level"), Some("DEBUG"));
    assert_eq!(value(round_open_sent, "target"), Some("admiralty"));
    assert_eq!(value(round_open_sent, "ship"), Some("2"));

    let round_open_received = only_line(&output, &[("kind", "RoundOpen"), ("round", "7"), ("dir", "recv")]);
    assert_eq!(value(round_open_received, "level"), Some("DEBUG"));
    assert_eq!(value(round_open_received, "target"), Some("ship::2"));
    assert_eq!(value(round_open_received, "ship"), Some("2"));

    let submit_sent = only_line(&output, &[("kind", "Submit"), ("round", "7"), ("dir", "send")]);
    assert_eq!(value(submit_sent, "target"), Some("ship::2"));
    let submit_accepted = only_line(&output, &[("kind", "Submit"), ("round", "7"), ("dir", "recv")]);
    assert_eq!(value(submit_accepted, "target"), Some("admiralty"));
    assert_eq!(value(submit_accepted, "ship"), Some("2"));

    let full_warning = only_line(&output, &[("level", "WARN"), ("round", "33")]);
    assert_eq!(value(full_warning, "target"), Some("admiralty"));
    assert_eq!(value(full_warning, "dir"), Some("send"));
    assert_eq!(value(full_warning, "ship"), Some("3"));
    assert!(value(full_warning, "message").is_some_and(|text| text.contains("full")));

    let discard_warning = only_line(&output, &[("level", "WARN"), ("round", "42")]);
    assert_eq!(value(discard_warning, "target"), Some("admiralty"));
    assert_eq!(value(discard_warning, "dir"), Some("recv"));
    assert_eq!(value(discard_warning, "ship"), Some("4"));
    assert!(value(discard_warning, "message").is_some_and(|text| text.contains("Discarded 2 submissions")));
    for round in ["40", "41"] {
        let lines = lines_with(&output, &[("target", "admiralty"), ("dir", "recv"), ("round", round)]);
        assert_eq!(lines.len(), 0, "a discarded submission was logged: {lines:?}");
    }
    only_line(
        &output,
        &[
            ("target", "admiralty"),
            ("dir", "recv"),
            ("round", "42"),
            ("kind", "Submit"),
        ],
    );

    let expire_turn_sent = only_line(&output, &[("kind", "ExpireTurn"), ("dir", "send")]);
    assert_eq!(value(expire_turn_sent, "target"), Some("cartographer"));
    assert_eq!(value(expire_turn_sent, "ship"), Some("5"));
    let expire_turn_received = only_line(&output, &[("kind", "ExpireTurn"), ("dir", "recv")]);
    assert_eq!(value(expire_turn_received, "target"), Some("admiralty"));
    assert_eq!(value(expire_turn_received, "ship"), Some("5"));

    let cartographer_warning = only_line(&output, &[("level", "WARN"), ("target", "cartographer")]);
    assert_eq!(value(cartographer_warning, "dir"), Some("recv"));
    assert_eq!(
        value(cartographer_warning, "message"),
        Some("Channel from admiralty is disconnected.")
    );

    let cartographer_gone_warning = only_line(&output, &[("level", "WARN"), ("target", "admiralty"), ("round", "1")]);
    assert_eq!(value(cartographer_gone_warning, "dir"), Some("send"));
    assert!(value(cartographer_gone_warning, "message").is_some_and(|text| text.contains("disconnected")));

    assert_interrupted_wait_logged(&output);

    only_line(&output, &[("kind", "SetMode"), ("dir", "send")]);
    only_line(&output, &[("kind", "SetMode"), ("dir", "recv")]);
    assert!(!output.contains("Simultaneous"), "the turn mode was logged: {output}");
}
