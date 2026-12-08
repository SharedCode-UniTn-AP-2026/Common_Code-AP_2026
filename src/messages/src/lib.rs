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
// - La funzione set_response_deadline(&mut self, response_deadline: u64) è logicamente sbagliata e crea della confusione e andrebbe rimossa :
//      Attualmente ...
//      - Nell'admiralty, il campo deadline influenza correttamente le deadline dei messaggi, ma deve essere settato a mano con la fn set_response_deadline
//      - Nelle ship il campo deadline non ha uno scopo pratico e deve essere settato con la fn set_response_deadline
//
//      Sarebbe necessario re-implementare alcune logiche in modo che il campo deadline dell'admiralty cambi solo con i messaggi
//      CartographerToAdmiralty::setDeadline e quello delle ship solo quando arriva AdmiraltyToShip::RoundOpen, contenente la deadline
// - (Opzionale) Implementare una logica di macchina a stati (come visto  lezione nel video) per ottimizzare il ciclo di vita dei messaggi
//      Eg: Welcome ->RoundOpen / RoundOpen -> Result, Gameover / Result -> RoundOpen
//
// - (Opzionale) Implementare un sistema di Interrupt per i messaggi Admiralty-Cartographer
// 
// 
// WAITING ON:
// - ShipView
// - SpectatorView
//
//
// RIMUOVERE
// fn set_response_deadline(&mut self, response_deadline: u64);
// per re implementarlo con una funzione, attualmente:
// - nel admiralty contraolla le deadline ma viene settato a mano
// - Nelle ship è presente ma non fa nulla
// re-implementalo in modo che ad admiralty vari con il cartographer setDeadline
// e per le navi ad ogni roundopen
//
// Crea macchina a stati per le sequenze di info
