//! Message definitions for the game communication protocol.
//!
//! This module defines the messages exchanged between the Admiralty,
//! Ships, and the Cartographer.
//!
//! Message types are organized according to the communicating
//! participants and the direction of communication.

// Defines messages exchanged between the Admiralty and the Cartographer,
// including game information and control commands.
mod cartographer_messages;

// Defines messages exchanged between the Admiralty and the Ships,
// including submissions, round updates, and game-related notifications.
mod ship_messages;

// Re-export all public message types to provide a unified access point
// without exposing the internal module structure.
#[allow(unused)]
pub use cartographer_messages::*;
#[allow(unused)]
pub use ship_messages::*;
