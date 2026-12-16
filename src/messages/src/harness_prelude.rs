//! Convenience module providing a unified entry point to the
//! communication library for the game harness.
//!
//! This module re-exports the main communication interfaces,
//! channel management components, and protocol message types,
//! simplifying their import and integration into the game harness.

// Re-export participant-specific channel managers, message management
// interfaces, and the function used to initialize all channel managers.
pub use crate::api::{
    admiralty::{AdmiraltyChannelManager, AdmiraltyMessageManager, ShipOrCartographer},
    cartographer::{CartographerChannelManager, CartographerMessageManager},
    generate_all_channel_managers,
    ship::{ShipChannelManager, ShipMessageManager},
};

// Re-export the channel generation interface, common channel management
// trait, and bidirectional communication endpoint types.
pub use crate::channels::{
    channel_generation::{ChannelGenerationInterface, ChannelGenerator},
    channel_management::*,
    channel_types::*,
};

// Re-export communication outcomes, shared information types,
// and protocol messages exchanged between game participants.
pub use crate::messages::{communication_utils::CommsOutcome, info_types::*, message_types::*};
