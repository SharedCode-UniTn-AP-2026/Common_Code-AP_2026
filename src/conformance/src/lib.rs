//! # Conformance suite
//!
//! Various traits and tests tied to the conformance suite:
//!
//! - the [`Chart`] trait and its suite, run with [`all`];
//! - the [`admiralty::Admiralty`] trait and its suite, run with [`admiralty::all`].
#![deny(unsafe_code)]
#![deny(clippy::pedantic)]
#![deny(missing_docs)]

pub mod admiralty;
mod chart;
pub mod island;

pub use chart::*;
