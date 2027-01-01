//! One conformance check per Admiralty obligation.
//!
//! Conventions for every check:
//!
//! - **One owner.** A property is asserted in one module only.
//! - **Both modes.** Every check runs in `Simultaneous` and `Sequential` mode.
//! - **At once or never.** Scripted Ships answer the moment a round opens, or not at all, so no
//!   assertion depends on when within the deadline a Ship answers. On-time Ships must still be
//!   scheduled within `round_deadline_ms`, which is why the deadline has a minimum.
//! - **Fixed seeds.** Each scenario has its own seed, printed on failure, so a failure reproduces.
//! - **Cite the Protocol.** Each check's doc comment names the section it tests, as
//!   `**Protocol 7.1**`, and the reading it chose where the Protocol is unclear.
//!
//! Helpers used by a single check live in that check's file; `helpers` only holds what is shared.

mod all;
mod chart_use;
mod determinism;
mod game_over;
mod helpers;
mod mail;
mod rejections;
mod rounds;
mod views;
mod welcome;

pub use all::{all, all_with, default_params};
pub use chart_use::chart_use;
pub use determinism::determinism;
pub use game_over::game_over;
pub use mail::mail;
pub use rejections::rejections;
pub use rounds::rounds;
pub use views::views;
pub use welcome::welcome;

#[cfg(test)]
pub(crate) use helpers::stub_chart::{StubChart, stub_map};
