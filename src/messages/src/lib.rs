//! This crate contains the messages API/lib
#![deny(unsafe_code)]
#![deny(clippy::pedantic)]
#![deny(missing_docs)]

/// Communication interfaces for the Admiralty, Ships,
/// and Cartographer.
pub mod api;
/// Channel types, generation, and management utilities.
pub mod channels;
/// Convenience re-exports of the types and interfaces
/// required by the game harness.
pub mod harness_prelude;
/// Message definitions, protocol payloads, and communication outcomes.
pub mod messages;

// TODO:
// - Change println! to logging
// - Le deadline sono sbagliate -> Passare ad Instants con i timestamp
// - (Opzionale) Implementare una logica di macchina a stati (come visto  lezione nel video) per ottimizzare il ciclo di vita dei messaggi
//      Eg: Welcome ->RoundOpen / RoundOpen -> Result, Gameover / Result -> RoundOpen
// - (Opzionale) Crea un helper per il retry di operazioni che falliscono per timeout
//
// - (Opzionale) Implementare un sistema di Interrupt per i messaggi Admiralty-Cartographer
//
// REFLECT ON MAIN:
// - Rejections moved inside RoundResult so that a ship recieves both
//
// WAITING ON:
// - ShipView
// - SpectatorView
