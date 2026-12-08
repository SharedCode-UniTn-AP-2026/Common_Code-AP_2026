# Plan: first prototype of the `logging` crate (issue #101)

1. Add the `shared`, `tracing` and `tracing-subscriber` dependencies.
2. Add `Source`, `Dir` and `LogContext`.
3. Add the `Loggable` trait, with one constant target per component.
4. Add `init`: JSON on `stderr`, filter from `RUST_LOG`.
5. Add an example, tests and a README.
6. Run formatting, clippy pedantic, tests and documentation.

Out of scope: `Logger`, relayed letters, `RoundScope`, ship spans, wide events, `GameRecord`.
