use geometry::Map;
use shared::*;
use views::{Event, Rejection, ShipView};

use crate::messages::info_types::{Action, Delivered, EndReason, Letter, Outcome};

/// # Ship-to-Admiralty messages
///
/// Messages sent by a Ship to the Admiralty as part of the communication
/// protocol.
///
/// A Ship submits its action and outgoing letters through [`ShipToAdmiralty::Submit`].
/// This message type implements [`Send`].
#[derive(Debug, PartialEq, Clone)]
pub enum ShipToAdmiralty
where
    Self: Send,
{
    /// Submits the Ship's action and outgoing letters for the current round.
    Submit {
        /// Round number for which the submission is intended.
        round: Round,

        /// Token received in RoundOpen, used to validate the submission.
        token: TurnToken,

        /// Action the Ship intends to perform during the round.
        action: Action,

        /// Letters to be relayed to other Ships (maximum 3 per submission).
        outbox: Vec<Letter>,
    },
}

/// # Admiralty-to-Ship messages
///
/// Messages sent by the Admiralty to a Ship during initialization, turn
/// processing, and game completion.
///
/// The map type `T` must implement [`Map`], [`Clone`], [`PartialEq`], and [`Send`].
/// This message type implements [`Send`].
#[derive(Debug, PartialEq)]
pub enum AdmiraltyToShip<T: Map + Clone + PartialEq + Send>
where
    Self: Send,
{
    /// Initializes a Ship before the first round begins.
    ///
    /// This is always the first message received by a Ship.
    Welcome {
        /// Unique identifier assigned to the receiving Ship.
        ship: ShipId,

        /// List of all Ships participating in the game.
        roster: Vec<ShipId>,

        /// Game parameters defining the numerical rules.
        params: Params,
        /// Map of the game world.
        map: T,
        /// Seed used to generate the weather for the game.
        weather_seed: Seed,
    },

    /// Opens a round for a Ship.
    ///
    /// The deadline is measured from the time this message is sent or received.
    RoundOpen {
        /// Number of the newly opened round.
        round: Round,

        /// Time available to submit an action, in milliseconds.
        deadline_ms: u32,

        /// Current game state visible to the receiving Ship.
        view: ShipView,

        /// Unique token required to submit an action for this round.
        token: TurnToken,
    },

    /// Reports the results of a completed round.
    ///
    /// The included view, events, letters, and rejection apply only to this recipient.
    RoundResult {
        /// Number of the completed round.
        round: Round,

        /// Updated game state visible to the receiving Ship.
        view: ShipView,

        /// Events the receiving Ship is allowed to observe.
        events: Vec<Event>,

        /// Letters received from other Ships during the round.
        inbox: Vec<Delivered>,

        /// Rejection reasons associated with invalid submissions or actions.
        rejected: Rejection,
    },

    /// Notifies a Ship that its participation in the game has ended.
    ///
    /// After receiving this message, the Ship must terminate its execution.
    GameOver {
        /// Round in which the Ship's participation ended.
        round: Round,

        /// Reason why the Ship's participation ended.
        reason: EndReason,

        /// Final game outcome, if available.
        outcome: Option<Outcome>,
    },
}

impl<T: Map + Clone + PartialEq + Send + Send> AdmiraltyToShip<T> {
    /// Attempts to clone this message for delivery to another recipient.
    ///
    /// System messages such as [`AdmiraltyToShip::Welcome`] and
    /// [`AdmiraltyToShip::GameOver`] can be cloned for broadcast. Messages
    /// intended for an individual Ship are not cloned.
    ///
    /// # Arguments
    ///
    /// * `self` - The message whose clone is requested.
    ///
    /// # Returns
    ///
    /// `Some` containing a clone for cloneable messages, or `None` when the
    /// message must not be duplicated.
    ///
    /// # Type Parameters
    ///
    /// `T` is the map type carried by [`AdmiraltyToShip::Welcome`]. It must
    /// implement [`Map`], [`Clone`], [`PartialEq`], and [`Send`].
    pub fn try_clone(&self) -> Option<AdmiraltyToShip<T>> {
        match self {
            AdmiraltyToShip::Welcome {
                ship,
                roster,
                params,
                map,
                weather_seed,
            } => Some(AdmiraltyToShip::Welcome {
                ship: *ship,
                roster: roster.clone(),
                params: *params,
                map: map.clone(),
                weather_seed: *weather_seed,
            }),
            AdmiraltyToShip::RoundOpen {
                round: _round,
                deadline_ms: _deadline_ms,
                view: _view,
                token: _token,
            } => {
                println!("RoundOpen should NOT be cloned");
                None
            }
            AdmiraltyToShip::RoundResult {
                round: _round,
                view: _view,
                events: _events,
                inbox: _inbox,
                rejected: _rejected,
            } => {
                println!("RoundResult should NOT be cloned");
                None
            }
            AdmiraltyToShip::GameOver { round, reason, outcome } => Some(AdmiraltyToShip::GameOver {
                round: *round,
                reason: *reason,
                outcome: outcome.clone(),
            }),
        }
    }
}
