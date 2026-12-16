//! A crate for managing messages between the Admiralty, Ships, and Cartographer.
//!
//! This crate provides the necessary structures, traits, and implementations to facilitate communication between the different components of the system. It includes channel management, message definitions, and communication outcomes to ensure reliable and efficient message passing in a concurrent environment.
//!
//! # Quick Start
//! After including this crate as a dependency in your `Cargo.toml` import  `messages::harness_prelude::*` to access all the types and traits that you will need.
//!
//! Check [Links](#links) to see the most important types and traits that you will need to implement your component.
//!
//! The prelude is intended to be used in the harness that starts the game; if instead you are implementing a Ship, the Cartographer, or the Admiralty, you should import only the types and traits that you need from the crate, such as [`crate::api::ship::ShipMessageManager`] or [`crate::api::admiralty::AdmiraltyMessageManager`].
//!
//! # Logging
//! The channel managers log every message they send or receive at `DEBUG` level, and every channel
//! failure as a `WARN`. Components do not call `log()` on these messages, or each one would be
//! written twice.
//!
//! Message lines show only the number of letters, so the Admiralty calls `logging::relayed` for
//! each letter it relays.
//!
//! A line with `dir` `send` records an attempt: if the message could not be sent, a `WARN` line follows.
//! The submissions that `receive_from_ship` and `receive_from_ship_or_cartographer` discard are counted in `WARN` lines,
//! one for those of other rounds and one for late ones, and not logged one by one.
//! The old submissions removed when a `RoundOpen` is sent are not logged. A `TimeOut` is not logged,
//! because the Admiralty reports missed deadlines itself. Once the disconnection of the Cartographer
//! has been logged, later calls return `NonExistent` without another line.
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
//! ## Cartographer commands during a round
//! `receive_from_ship` does not return until the Ship answers or the deadline passes. To act on a command such as
//! `ExpireTurn` before that, the Admiralty calls
//! [`receive_from_ship_or_cartographer`](crate::api::admiralty::AdmiraltyMessageManager::receive_from_ship_or_cartographer),
//! whose documentation has an example. The example also handles `Pause` and `Resume`, using
//! [`extend_deadlines`](crate::api::admiralty::AdmiraltyMessageManager::extend_deadlines) so that a pause does not
//! use up the Ships' time.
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
// - (Opzionale) Implementare una logica di macchina a stati (come visto  lezione nel video) per ottimizzare il ciclo di vita dei messaggi
//      Eg: Welcome ->RoundOpen / RoundOpen -> Result, Gameover / Result -> RoundOpen
//
// REFLECT ON MAIN:
// - Rejections moved inside RoundResult so that a ship recieves both
