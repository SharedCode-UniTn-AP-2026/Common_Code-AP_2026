//! [`Chart`] shared types definition and conformance suite tests

mod chart_trait;
mod conformance;
mod errors;

pub use chart_trait::Chart;
pub use conformance::*;
pub use errors::{GenErrItem, GenError};
