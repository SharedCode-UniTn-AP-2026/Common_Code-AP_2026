//! Shared logging for the project, built on `tracing`.
//!
//! This is the only crate that writes logs: do not depend on `tracing` directly.
//!
//! # Who does what
//!
//! | You are | You use |
//! |---|---|
//! | The final binary | [`init`] or [`init_with`], once |
//! | A group that defines protocol messages | [`Loggable`], with [`Fields`] |
//! | The Admiralty (referee) | [`GameScope`], [`RoundScope`], [`relayed`] |
//! | A ship | [`ShipRound`], [`warn`], [`info`], [`trace`] |
//! | Any component, for its own bugs | [`error`] |
//!
//! # Setup
//!
//! Only the final binary starts the logging, once, before spawning threads.
//! [`init`] writes on `stderr`, [`init_with`] writes on any writer, such as a file.
//!
//! ```no_run
//! # fn main() -> Result<(), ap_2026_common_code_logging::InitError> {
//! let file = std::fs::File::create("game.jsonl")?;
//! ap_2026_common_code_logging::init_with("debug", std::sync::Mutex::new(file))?;
//! # Ok(())
//! # }
//! ```
//!
//! # Levels
//!
//! - `ERROR`: a bug in the component that is logging. Use [`error`].
//! - `WARN`: another component misbehaved, the game goes on. Use [`warn`].
//! - `INFO`: the story of the game. Use [`info`].
//! - `DEBUG`: messages and relayed letters. Written by [`Loggable::log`] and [`relayed`].
//! - `TRACE`: your own internal details. Use [`trace`].
//!
//! The filter is a threshold: `info` shows `ERROR`, `WARN` and `INFO`.
//! Messages and relayed letters are only written with `debug`, and such a log
//! may hold clues and positions. `RUST_LOG`, if set, replaces the filter in the code.
//! A different threshold for a component looks like `info,admiralty=debug`.
//!
//! # Rounds
//!
//! [`GameScope::round`] gives a [`RoundScope`], which writes one summary line when it is dropped.
//! [`RoundScope::rejected`], [`RoundScope::deadline_missed`] and [`RoundScope::sunk`]
//! count and log in one call: use them instead of [`warn`] and [`info`].
//! [`RoundScope::accepted`] only counts. A ship uses [`ShipRound`] and [`warn`].
//!
//! # Examples
//!
//! A message: `kind` is its stable name, `fields` holds what can be filtered on.
//! The whole `Debug` output is logged, so write it by hand when a field is secret.
//!
//! ```
//! use std::fmt;
//!
//! use ap_2026_common_code_logging::{Dir, Fields, LogContext, Loggable, Source};
//! use shared::ShipId;
//!
//! struct Submit {
//!     ship: ShipId,
//!     secret: u64,
//! }
//!
//! impl fmt::Debug for Submit {
//!     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
//!         // `secret` is left out on purpose.
//!         f.debug_struct("Submit").field("ship", &self.ship).finish_non_exhaustive()
//!     }
//! }
//!
//! impl Loggable for Submit {
//!     fn kind(&self) -> &'static str {
//!         "Submit"
//!     }
//!
//!     fn fields(&self) -> Fields {
//!         Fields {
//!             // Written by hand only to keep the example short: in real code the
//!             // name comes from the conversion function of the action.
//!             action: Some("Moor"),
//!             ..Fields::default()
//!         }
//!     }
//! }
//!
//! let message = Submit { ship: ShipId(2), secret: 7 };
//! let ctx = LogContext {
//!     round: Some(3),
//!     dir: Some(Dir::Recv),
//!     ship: Some(message.ship),
//!     ..LogContext::new(Source::Admiralty)
//! };
//! message.log(ctx);
//! # let _ = message.secret;
//! ```
//!
//! That call writes one JSON line like this one (shown on several lines).
//! Fields that are `None` are not written, and `secret` is not there.
//!
//! ```text
//! {
//!   "level": "DEBUG",
//!   "target": "admiralty",
//!   "fields": {
//!     "message": "message",
//!     "round": 3, "ship": 2, "dir": "recv",
//!     "kind": "Submit", "action": "Moor",
//!     "msg": "Submit { ship: ShipId(2), .. }"
//!   }
//! }
//! ```
//!
//! A [`Fields`] cell is written as `cell_q` and `cell_r`, and `other_ship`,
//! `rejection`, `reason`, `island` and `response` follow the same rule.
//! Use these names in `RUST_LOG` or to search the file.
//!
//! The Admiralty counts a game: one [`RoundScope`] per round, one summary line
//! for the round and one for the game, both written when dropped.
//!
//! ```
//! use ap_2026_common_code_logging::{Fields, GameScope, LogContext, Source};
//! use shared::ShipId;
//!
//! let mut game = GameScope::new();
//! for n in 1..=2 {
//!     let mut round = game.round(n);
//!     let ctx = LogContext {
//!         round: Some(n),
//!         ship: Some(ShipId(1)),
//!         ..LogContext::new(Source::Admiralty)
//!     };
//!     round.accepted();
//!     round.rejected(
//!         ctx,
//!         Fields {
//!             // In real code: the name given by the conversion function.
//!             rejection: Some("NotMoored"),
//!             ..Fields::default()
//!         },
//!     );
//!     round.deadline_missed(ctx);
//! } // the round line is written here
//! // the game line is written when `game` is dropped
//! ```
//!
//! A ship, on its own thread: events written while [`ShipRound`] is alive
//! carry the round number.
//!
//! ```
//! use ap_2026_common_code_logging::{Fields, LogContext, ShipRound, Source, warn};
//! use shared::ShipId;
//!
//! let me = ShipId(4);
//! let _round = ShipRound::enter(me, 5);
//! let ctx = LogContext::new(Source::Ship(me));
//! warn(ctx, Fields::default(), "the island refused my request");
//! ```
//!
//! # Rules
//!
//! - Take `action`, `rejection` and `reason` from conversion functions, do not type them.
//! - Do not override [`Loggable::log`].
//! - Build [`LogContext`] and [`Fields`] with `..`.
//! - Never log the generation seed or the turn mode.
//!

//! Do not change these
#![deny(unsafe_code)]
#![deny(clippy::pedantic)]
#![deny(missing_docs)]

mod context;
mod events;
mod init;
mod loggable;
mod scope;
mod target;

pub use context::{Dir, Fields, LogContext, Source};
pub use events::{error, info, relayed, trace, warn};
pub use init::{InitError, init, init_with};
pub use loggable::Loggable;
pub use scope::{GameScope, RoundScope, ShipRound};

#[cfg(test)]
mod tests;
