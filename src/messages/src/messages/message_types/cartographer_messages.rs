use shared::{Round, ShipId, TurnMode};
use views::{Event, SpectatorView};

use crate::messages::info_types::Relayed;

/// # Cartographer-to-Admiralty messages
///
/// Control messages sent by the Cartographer to the Admiralty.
/// This message type implements [`Send`].
#[derive(Debug, PartialEq, Clone)]
pub enum CartographerToAdmiralty
where
    Self: Send,
{
    /// Pauses game execution.
    Pause,

    /// Resumes game execution after a pause.
    Resume,

    /// Advances the game by exactly one round, then pauses.
    Step,

    /// Changes the game scheduling mode.
    SetMode {
        /// Scheduling mode to activate.
        mode: TurnMode,
    },

    /// Changes the deadline for subsequent rounds.
    SetDeadline {
        /// New round deadline, in milliseconds.
        deadline_ms: u32,
    },

    /// Immediately expires the specified Ship's current turn.
    ///
    /// The expired turn is treated as though the Ship submitted `Action::Hold`.
    ExpireTurn {
        /// Identifier of the Ship whose turn must expire.
        ship: ShipId,
    },

    /// Requests a complete snapshot of the game state.
    Dump,
}

/// # Admiralty-to-Cartographer messages
///
/// State reports sent by the Admiralty to the Cartographer.
/// This message type implements [`Send`].
#[derive(Debug, PartialEq)]
pub enum AdmiraltyToCartographer
where
    Self: Send,
{
    /// Reports the complete game state and events for a round.
    State {
        /// Round number associated with the reported state.
        round: Round,

        /// Complete, unfiltered view of the game state.
        state: SpectatorView,

        /// Events generated during the round.
        events: Vec<Event>,

        /// Current game scheduling mode.
        mode: TurnMode,

        /// Letters relayed between Ships during the round.
        letters: Vec<Relayed>,
    },
}
