//! # Admiralty conformance suite
//!
//! Checks a team's Admiralty against the Protocol. The suite supplies everything around the
//! Admiralty: a stub [`Chart`](crate::Chart) whose rules it controls, six scripted Ships, the seed,
//! the turn mode and the [`Params`](shared::Params). The Admiralty plays one whole game per
//! scenario through [`Admiralty::play`] and returns the [`Outcome`](messages::messages::info_types::Outcome)
//! and a [`GameRecord`]. The suite then checks what every Ship received and what was returned.
//!
//! A team runs it from one test:
//!
//! ```ignore
//! #[test]
//! fn admiralty_conforms() {
//!     conformance::admiralty::all::<MyAdmiralty>();
//! }
//! ```
//!
//! Every check runs in both turn modes. A failure panics with a `[conformance] admiralty …` line
//! naming the scenario, its fixed seed, the mode and the `Params`, so it can be reproduced. An
//! Admiralty that panics or does not finish in time fails with a named message instead of freezing
//! the test run.
//!
//! Points where the Protocol is unclear are read as the check's doc comment says; they are listed
//! for the Working Group in the plan that introduced this suite.

mod admiralty_trait;
mod conformance;
mod record;

#[cfg(test)]
mod tests;

pub use admiralty_trait::{Admiralty, welcome_map};
pub use conformance::*;
pub use record::{GameRecord, Turn};
