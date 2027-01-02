//! # Conformance suite
//!
//! Various traits and tests tied to the conformance suite:
//!
//! - the [`Chart`] trait with its errors
//! - the [`conformance`] module with all their tests
#![deny(unsafe_code)]
#![deny(clippy::pedantic)]
#![deny(missing_docs)]

mod admiralty;
mod chart;
mod island;

pub use chart::{Chart, GenErrItem, GenError};

/// Conformance tests
#[cfg(any(test, feature = "test-utils"))]
pub mod conformance {
    pub use super::chart::conformance as chart;
    /// Conformance tests for `Admiralty`
    pub mod admiralty {
        pub use super::super::admiralty::*;
    }
    /// Conformance tests for `Island`
    pub mod island {
        pub use super::super::island::*;
    }
}
