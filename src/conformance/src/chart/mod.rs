//! [`Chart`] shared types definition and conformance suite tests

mod action;
mod chart_trait;
mod conformance;
mod errors;
mod outcome;

use action::Action;
pub use chart_trait::Chart;
pub use conformance::*;
pub use errors::{GenErrItem, GenError};
pub use outcome::{Outcome, ShipStanding};
