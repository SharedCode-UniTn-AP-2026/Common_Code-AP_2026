//! Core definitions of the game communication protocol.
//!
//! This module organizes message definitions, shared information types,
//! and communication utilities used by the Admiralty, Ships,
//! and the Cartographer.

/// Utility types used to represent communication results and
/// handle message exchange outcomes.
pub mod communication_utils;

/// Shared data structures representing actions, events, letters,
/// reports, rejections, and game outcomes.
///
/// These types are used as payloads within protocol messages.
pub mod info_types;

/// Message definitions exchanged between the game participants,
/// organized according to the direction of communication.
pub mod message_types;
