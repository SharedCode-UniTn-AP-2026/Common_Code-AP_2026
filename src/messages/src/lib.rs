//! A crate for managing messages between the Admiralty, Ships, and Cartographer.
//!
//! This crate provides the necessary structures, traits, and implementations to facilitate communication between the different components of the system. It includes channel management, message definitions, and communication outcomes to ensure reliable and efficient message passing in a concurrent environment.
//!
//! # Quick Start
//! After including this crate as a dependency in your `Cargo.toml` import  `messages::harness_prelude::*` to access all the types and traits that you will need.
//!
//! Check [Links](#links) to see the most important types and traits that you will need to implement your component.
//!
//! The prelude is intended to be used in the harness that starts the game; if instead you are implementing a Ship, the Cartographer, or the Admiralty, you should import only the types and traits that you need from the crate, such as [`messages::api::ship::ShipMessageManager`] or [`messages::api::admiralty::AdmiraltyMessageManager`].
//!
//! # Examples
//! A lot of the examples are in the `tests` folder, which is compiled and run as part of the crate's test suite.
//!
//! ## Channel generation
//! ```ignore
//! let (mut admiralty, ships, cartographer) = generate_all_channel_managers::<DefaultMap>(10);
//! ```
//!
//! ## Admiralty to Ship communication
//! ```ignore
//! let (mut adm, ships, _) = generate_all_channel_managers::<DefaultMap>(10);
//!
//! for (shipid, channel) in ships.iter() {
//!     adm.send_to_ship(*shipid, round_open(1, 1000));
//!
//!     match channel.send_to_admiralty(submit(1, 1)) {
//!         CommsOutcome::Success(_) => {}
//!         CommsOutcome::Full => panic!("SHP->ADM FULL, message could not be sent."),
//!         CommsOutcome::TimeOut => panic!("SHP->ADM TIMEOUT, message could not be sent."),
//!         CommsOutcome::NonExistent => panic!("SHP->ADM NONEXISTENT, message could not be sent."),
//!     }
//! }
//! ```
//!
//! ## Admiralty and Cartographer communication
//! ```ignore
//! let (mut adm, _, cht) = generate_all_channel_managers::<DefaultMap>(10);
//!
//! match adm.send_to_cartographer(new_admiralty_to_cartographer()) {
//!     CommsOutcome::Success(_) => {}
//!     CommsOutcome::Full => panic!("ADM->CHT FULL, message could not be sent."),
//!     CommsOutcome::TimeOut => panic!("ADM->CHT TIMEOUT, message could not be sent."),
//!     CommsOutcome::NonExistent => panic!("ADM->CHT NONEXISTENT, message could not be sent."),
//! }
//!
//! match cht.try_receive_from_admiralty() {
//!     CommsOutcome::Success(rec) => match rec {
//!         Some(data) => assert_eq!(new_admiralty_to_cartographer(), data),
//!         None => panic!("ADM->CHT SUCCESS, but message is None."),
//!     },
//!     CommsOutcome::Full => panic!("ADM->CHT FULL, message could not be recv."),
//!     CommsOutcome::TimeOut => panic!("ADM->CHT TIMEOUT, message could not be recv."),
//!     CommsOutcome::NonExistent => panic!("ADM->CHT NONEXISTENT, message could not be recv."),
//! }
//! ```
//!
//! # Links
//! Links to the most important types and traits that you will need to implement your component.
//!
//! ## Channel managers
//! - [`crate::harness_prelude::AdmiraltyChannelManager`]: Admiralty core API
//! - [`crate::harness_prelude::ShipChannelManager`]: Ship core API
//! - [`crate::harness_prelude::CartographerChannelManager`]: Cartographer core API
//!
//! ## Utilities
//! - [`crate::harness_prelude::CommsOutcome`]: Possible communication outcomes
//!
//! ## Message types
//! - [`crate::harness_prelude::AdmiraltyToShip`]: Messages sent from the Admiralty to a Ship
//! - [`crate::harness_prelude::ShipToAdmiralty`]: Messages sent from a Ship to the Admiralty
//! - [`crate::harness_prelude::AdmiraltyToCartographer`]: Messages sent from the Admiralty to the Cartographer
//! - [`crate::harness_prelude::CartographerToAdmiralty`]: Messages sent from the Cartographer to the Admiralty
//!
//! ## Channel Generation
//! - [`crate::harness_prelude::generate_all_channel_managers`]: Core function to generate the channel managers. Uses [`crate::harness_prelude::ChannelGenerator`] internally to create the channels and channel managers.
//! - [`crate::harness_prelude::ChannelGenerator`]: Utility for generating channels.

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
// - (Opzionale) Implementare una logica di macchina a stati (come visto  lezione nel video) per ottimizzare il ciclo di vita dei messaggi
//      Eg: Welcome ->RoundOpen / RoundOpen -> Result, Gameover / Result -> RoundOpen
// - (Opzionale) Crea un helper per il retry di operazioni che falliscono per timeout
//
// - (Opzionale) Implementare un sistema di Interrupt per i messaggi Admiralty-Cartographer
// - Fare un checker per le lettere
//
// REFLECT ON MAIN:
// - Rejections moved inside RoundResult so that a ship recieves both
//
// WAITING ON:
// - ShipView
// - SpectatorView
