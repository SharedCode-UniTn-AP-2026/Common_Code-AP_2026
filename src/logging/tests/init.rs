//! Tests of `init`. They share the global subscriber, hence a separate file with one test.

use ap_2026_common_code_logging::init;

#[test]
fn second_call_returns_an_error() {
    assert!(init("info").is_ok());
    assert!(init("info").is_err());
}
