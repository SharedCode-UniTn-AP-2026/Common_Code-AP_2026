use std::io::Write;
use std::sync::{Arc, Mutex};

use shared::ShipId;
use tracing_subscriber::EnvFilter;

use crate::*;

/// In-memory destination for the log lines.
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

/// Runs `action` and returns what it logged on this thread.
fn capture(action: impl FnOnce()) -> String {
    let buffer = Buffer::default();
    let writer = buffer.clone();
    let subscriber = init::build(EnvFilter::new("trace"), move || writer.clone());
    tracing::subscriber::with_default(subscriber, action);
    let bytes = buffer.0.lock().expect("poisoned lock").clone();
    String::from_utf8(bytes).expect("logs are UTF-8")
}

#[derive(Debug)]
struct Bombard;

impl Loggable for Bombard {
    fn kind(&self) -> &'static str {
        "Submit"
    }

    fn fields(&self) -> Fields {
        Fields {
            action: Some("Bombard"),
            other_ship: Some(1),
            ..Fields::default()
        }
    }
}

fn context() -> LogContext {
    LogContext {
        round: Some(12),
        dir: Some(Dir::Recv),
        ship: Some(ShipId(3)),
        ..LogContext::new(Source::Admiralty)
    }
}

#[test]
fn message_has_standard_and_filterable_fields() {
    let out = capture(|| Bombard.log(context()));
    for expected in [
        r#""level":"DEBUG""#,
        r#""target":"admiralty""#,
        r#""round":12"#,
        r#""ship":3"#,
        r#""dir":"recv""#,
        r#""kind":"Submit""#,
        r#""action":"Bombard""#,
        r#""other_ship":1"#,
        r#""msg":"Bombard""#,
    ] {
        assert!(out.contains(expected), "missing {expected} in {out}");
    }
}

#[test]
fn omits_missing_values() {
    let out = capture(|| Bombard.log(LogContext::new(Source::Admiralty)));
    for absent in [r#""round""#, r#""ship""#, r#""dir""#, r#""rejection""#] {
        assert!(!out.contains(absent), "unexpected {absent} in {out}");
    }
}

#[test]
fn uses_one_target_per_source() {
    let cases = [
        (Source::Chart, "chart"),
        (Source::Cartographer, "cartographer"),
        (Source::Ship(ShipId(0)), "ship::0"),
        (Source::Ship(ShipId(1)), "ship::1"),
        (Source::Ship(ShipId(2)), "ship::2"),
        (Source::Ship(ShipId(3)), "ship::3"),
        (Source::Ship(ShipId(4)), "ship::4"),
        (Source::Ship(ShipId(5)), "ship::5"),
        (Source::Ship(ShipId(6)), "ship::unknown"),
    ];
    for (source, target) in cases {
        let out = capture(|| Bombard.log(LogContext::new(source)));
        let expected = format!(r#""target":"{target}""#);
        assert!(out.contains(&expected), "missing {expected} in {out}");
    }
}

#[test]
fn each_function_writes_its_level() {
    let ctx = context();
    let out = capture(|| {
        error(ctx, Fields::default(), "a");
        warn(ctx, Fields::default(), "b");
        info(ctx, Fields::default(), "c");
        trace(ctx, Fields::default(), "d");
    });
    for expected in [
        r#""level":"ERROR""#,
        r#""level":"WARN""#,
        r#""level":"INFO""#,
        r#""level":"TRACE""#,
    ] {
        assert!(out.contains(expected), "missing {expected} in {out}");
    }
}

#[test]
fn events_write_their_fields() {
    let fields = Fields {
        cell: Some((3, -1)),
        rejection: Some("NotMoored"),
        reason: Some("HitRock"),
        island: Some(2),
        response: Some("Refused"),
        ..Fields::default()
    };
    let out = capture(|| warn(LogContext::new(Source::Ship(ShipId(3))), fields, "refused"));
    for expected in [
        r#""message":"refused""#,
        r#""target":"ship::3""#,
        r#""cell_q":3"#,
        r#""cell_r":-1"#,
        r#""rejection":"NotMoored""#,
        r#""reason":"HitRock""#,
        r#""island":2"#,
        r#""response":"Refused""#,
    ] {
        assert!(out.contains(expected), "missing {expected} in {out}");
    }
}

#[test]
fn relayed_writes_sender_and_recipient() {
    let out = capture(|| relayed(context(), ShipId(3), ShipId(1), "hello"));
    for expected in [
        r#""message":"relayed""#,
        r#""from":3"#,
        r#""to":1"#,
        r#""text":"hello""#,
    ] {
        assert!(out.contains(expected), "missing {expected} in {out}");
    }
    assert!(!out.contains("clues"));
}

#[test]
fn long_letters_are_cut() {
    let text = "è".repeat(1000);
    let out = capture(|| relayed(context(), ShipId(3), ShipId(1), &text));
    assert_eq!(out.matches('è').count(), 256);
}

#[test]
fn round_and_game_write_only_counters() {
    let out = capture(|| {
        let mut game = GameScope::new();
        let mut round = game.round(12);
        round.accepted();
        round.accepted();
        round.rejected(context(), Fields::default());
    });
    let totals: Vec<&str> = out
        .lines()
        .filter(|line| line.contains(r#""message":"close""#) || line.contains("game summary"))
        .collect();
    assert_eq!(totals.len(), 2, "unexpected output: {out}");
    for line in totals {
        for expected in [r#""accepted":2"#, r#""rejected":1"#, r#""missed":0"#, r#""sunk":0"#] {
            assert!(line.contains(expected), "missing {expected} in {line}");
        }
        assert!(!line.contains(r#""ship""#), "unexpected ship in {line}");
    }
}

#[test]
fn counting_and_logging_happen_together() {
    let out = capture(|| {
        let mut game = GameScope::new();
        let mut round = game.round(12);
        round.rejected(context(), Fields::default());
        round.deadline_missed(context());
        round.sunk(context(), Fields::default());
    });
    for expected in [
        r#""message":"rejected""#,
        r#""message":"deadline missed""#,
        r#""message":"ship sunk""#,
        r#""rejected":1"#,
        r#""missed":1"#,
        r#""sunk":1"#,
    ] {
        assert!(out.contains(expected), "missing {expected} in {out}");
    }
}

#[test]
fn ship_round_is_attached_to_events() {
    let out = capture(|| {
        let _round = ShipRound::enter(ShipId(2), 7);
        trace(LogContext::new(Source::Ship(ShipId(2))), Fields::default(), "thinking");
    });
    assert!(out.contains(r#""n":7"#), "unexpected output: {out}");
}
