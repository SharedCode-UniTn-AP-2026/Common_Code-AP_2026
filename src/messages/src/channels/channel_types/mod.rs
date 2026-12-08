//! Communication channel types used by the game participants.
//!
//! This module exposes the channel structures that encapsulate
//! the sending and receiving endpoints required for bidirectional
//! communication between the Admiralty, Ships, and the Cartographer.

// Defines the communication channel structures and their associated interfaces.
mod channel_types;

// Re-exports the public channel types, allowing other modules
// to access them directly through the parent module.
#[allow(unused)]
pub use channel_types::*;
