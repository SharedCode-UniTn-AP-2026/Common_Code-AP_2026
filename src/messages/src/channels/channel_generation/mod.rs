//! Channel generation infrastructure for the communication system.
//!
//! This module provides the mechanisms required to create and distribute
//! bidirectional communication channels between the Admiralty, Ships,
//! and the Cartographer.

// Defines the channel generator, endpoint structures, and generation traits.
mod channel_generator;

// Implements channel creation and endpoint distribution using bounded channels.
mod channel_generator_api;

// Re-exports the public channel generation types and interfaces,
// allowing external modules to access them directly.
#[allow(unused)]
pub use channel_generator::*;
