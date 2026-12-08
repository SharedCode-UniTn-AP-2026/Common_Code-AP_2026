//! Common information types used by the game communication protocol.
//!
//! This module defines the data exchanged between game participants,
//! including Ship actions, game events, inter-Ship correspondence,
//! rejection reasons, reports, and game outcomes.
//!
//! These types are used as building blocks for the message definitions
//! exchanged between the Admiralty, Ships, and the Cartographer.

// Defines the actions that a Ship can submit during a game round.
mod actions;

// Defines the reasons why a Ship's participation in the game ends,
// including the possible causes of sinking.
mod end_reason;

// Defines outgoing letters, delivered letters, and records of
// correspondence relayed by the Admiralty.
mod letters;

// Defines the final game outcomes and Ship standings.
mod outcome;

// Re-export all public information types to provide a unified
// access point without exposing the internal module structure.
#[allow(unused)]
pub use actions::*;
#[allow(unused)]
pub use end_reason::*;
#[allow(unused)]
pub use letters::*;
#[allow(unused)]
pub use outcome::*;
