//! This crate contains the messages API/lib
#![deny(unsafe_code)]
#![deny(clippy::pedantic)]
#![deny(missing_docs)]

pub mod api;
pub mod channels;
pub mod harness_prelude;
pub mod messages;

// TODO:
// - Docum
// - Tetsts
// - Change println! to logging
// - Reflect changes in protocol
// - Risolvere il problema dovuto ad admiralty che non pulisce il canale prima di ricevere un messaggio dalle navi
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
// WAITING ON:
// - ShipView
// - SpectatorView
//
// PROTOCOL REFLECT:
// - SunkReason was added because a ship has to know who shot it even if it dies
// - Rejected was put in RoundResult to avoid conflicts between the different TurnMode and it makes more sense generally
// - Added a Relayed letter to solve #34
// - Deadlines for the cartographer
// - Added rejects TooManyClues and TooManyChars
//
// RIOMUOVERE
// fn set_response_deadline(&mut self, response_deadline: u64);
// per re implementarlo con una funzione, attualmente:
// - nel admiralty contraolla le deadline ma viene settato a mano
// - Nelle ship è presente ma non fa nulla
// re-implementalo in modo che ad admiralty vari con il cartographer setDeadline
// e per le navi ad ogni roundopen
//
// Crea macchina a stati per le sequenze di info
