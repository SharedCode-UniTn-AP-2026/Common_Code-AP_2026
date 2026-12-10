//! [`Chart`] shared types definition and conformance suite tests

mod chart_trait;
mod conformance;
mod errors;
mod helpers;
mod methods;
mod outcome;

pub use chart_trait::Chart;
pub use conformance::*;
pub use errors::{GenErrItem, GenError};
pub use methods::*;
pub use outcome::{Outcome, ShipStanding};
