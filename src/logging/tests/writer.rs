//! Test of `init_with`. It installs the global subscriber, hence a separate file with one test.

use std::io::Write;
use std::sync::{Arc, Mutex};

use ap_2026_common_code_logging::{LogContext, Loggable, Source, init_with};

#[derive(Debug)]
struct Ping;

impl Loggable for Ping {
    fn kind(&self) -> &'static str {
        "Ping"
    }
}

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

#[test]
fn writes_on_the_given_writer() {
    let buffer = Buffer::default();
    let writer = buffer.clone();
    assert!(init_with("debug", move || writer.clone()).is_ok());

    Ping.log(LogContext::new(Source::Admiralty));

    let bytes = buffer.0.lock().expect("poisoned lock").clone();
    let output = String::from_utf8(bytes).expect("logs are UTF-8");
    assert!(output.contains(r#""kind":"Ping""#), "unexpected output: {output}");
}
