//! Channel management infrastructure for the communication system.
//!
//! This module provides the abstractions required to manage communication
//! channels and their associated endpoints.

// Defines the channel management types and interfaces.
mod channel_manager;

// Re-exports the public channel management components,
// allowing direct access through the parent module.
#[allow(unused)]
pub use channel_manager::*;
