//! One conformance test module per [`Chart`](crate::Chart) method.
//!
//! Conventions for every check:
//!
//! - **One owner.** A property lives in the module of the method whose return value it asserts.
//!   `apply` and `advance_round` return no state, so they own the properties about the effect of
//!   the action or round they run. A property is asserted in one module only.
//! - **Every seed.** Seeds are random on every run, so a check must hold for every seed a
//!   conforming Chart may draw. A property that holds only for some seeds is rewritten or dropped.
//! - **Cite the spec.** Each check's doc comment names the section it tests, as `**Main 2.3**` or
//!   `**Protocol 8.2**`.
//!
//! Helpers used by a single test live in that test's module; `helpers` only holds what is shared.

mod advance_round;
mod all;
mod apply;
mod generate;
mod helpers;
mod is_sunken;
mod learn;
mod map;
mod outcome;
mod params;
mod round;
mod spectator_view;
mod validate;
mod view_for;
mod weather_seed;

pub use advance_round::advance_round;
pub use all::all;
pub use apply::apply;
pub use generate::generate;
pub use is_sunken::is_sunken;
pub use learn::learn;
pub use map::map;
pub use outcome::outcome;
pub use params::params;
pub use round::round;
pub use spectator_view::spectator_view;
pub use validate::validate;
pub use view_for::view_for;
pub use weather_seed::weather_seed;
