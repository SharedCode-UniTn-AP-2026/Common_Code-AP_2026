use super::{GenError, Outcome};
use geometry::{Cell, Map};
use messages::messages::info_types::Action;
use shared::{IslandId, Params, Rejection, Report, Round, Seed, ShipId};
use std::fmt::Debug;
use views::{Rejection, ShipView, SpectatorView};

/// Trait for [`Chart`]
pub trait Chart: Sized {
    /// A Validated action
    type ValidatedAction: Debug;

    /// Generate the archipelago, returns a [`GenError`] if some step fails
    ///
    /// # Errors
    ///
    /// See [`GenError`] definitions
    fn generate(seed: Seed, params: &Params) -> Result<Self, GenError>;

    /// Decide whether an action is legal. The only way to obtain a `ValidatedAction`.
    ///
    /// # Errors
    ///
    /// See [`Rejection`] definitions
    fn validate(&self, ship: ShipId, action: &Action) -> Result<Self::ValidatedAction, Rejection>;

    /// Apply an already validated action. Cannot fail.
    fn apply(&mut self, action: Self::ValidatedAction);

    /// End of round: the round number advances and the Islands take their turn.
    fn advance_round(&mut self) -> Vec<Report>;

    /// What a [`Ship`] is permitted to see.
    fn view_for(&self, ship: ShipId) -> Option<ShipView>;

    /// What a spectator sees: everything.
    fn spectator_view(&self) -> SpectatorView;

    /// Outcome of the game
    fn outcome(&self) -> Option<Outcome>;

    /// Parameters passed at [`Chart::generate()`]
    fn params(&self) -> Params;

    /// The [`Chart`] [`Map`]
    fn map(&self) -> &impl Map;

    /// The weather [`Seed`]
    fn weather_seed(&self) -> Seed;

    /// The current [`Round`]
    fn round(&self) -> Round;

    /// Tells wether [`ShipId`] has been sunken
    fn is_sunken(&self, ship_id: ShipId) -> bool;

    /// [`ShipId`] learns new [`Clues`] when messages are exchanged
    fn learn(&mut self, to: ShipId, clues: &[Clue]);
}
