use std::fmt;

use crate::messages::info_types::{
    Action, Delivered, EndReason, Letter, MAX_CHARACTERS, MAX_CLUES, MAX_LETTERS, Outcome,
};
use geometry::Map;
use logging::{Fields, Loggable};
use shared::{Params, Round, Seed, ShipId, TurnToken};
use views::MailRefused::{TooMuchCharacters, TooMuchClues, TooMuchMessages};
use views::RoundError::{StaleToken, WrongRound};
use views::{Event, MailRefused, Rejection, ShipView};

/// # Ship-to-Admiralty messages
///
/// Messages sent by a Ship to the Admiralty as part of the communication
/// protocol.
///
/// A Ship submits its action and outgoing letters through [`ShipToAdmiralty::Submit`].
/// This message type implements [`Send`].
///
/// `Debug` writes the number of letters in `outbox` instead of their contents, because
/// a submission is logged before [`ShipToAdmiralty::check_letters`] and its letters can
/// have any size.
#[derive(PartialEq, Clone)]
pub enum ShipToAdmiralty {
    /// Submits the Ship's action and outgoing letters for the current round.
    Submit {
        /// Round number for which the submission is intended.
        round: Round,

        /// Token received in `RoundOpen`, used to validate the submission.
        token: TurnToken,

        /// Action the Ship intends to perform during the round.
        action: Action,

        /// Letters to be relayed to other Ships (at most [`MAX_LETTERS`] per submission).
        outbox: Vec<Letter>,
    },
}

impl ShipToAdmiralty {
    pub(crate) fn round(&self) -> Round {
        let ShipToAdmiralty::Submit { round, .. } = self;
        *round
    }

    /// Checks the letters of a submission against the letter limits.
    ///
    /// Reports the first limit broken. The number of letters is checked first,
    /// then each letter in order, with its Clues checked before its text. An error means the
    /// Admiralty rejects the whole submission, action included.
    ///
    /// # Errors
    ///
    /// Returns [`MailRefused::TooMuchMessages`] when the outbox holds more than
    /// [`MAX_LETTERS`] letters, [`MailRefused::TooMuchClues`] when a letter holds
    /// more than [`MAX_CLUES`] Clues, and [`MailRefused::TooMuchCharacters`] when
    /// a letter text holds more than [`MAX_CHARACTERS`] characters.
    pub fn check_letters(&self) -> Result<(), MailRefused> {
        let ShipToAdmiralty::Submit { outbox, .. } = self;
        if outbox.len() > MAX_LETTERS {
            return Err(MailRefused::TooMuchMessages);
        }
        for letter in outbox {
            if letter.clues.len() > MAX_CLUES {
                return Err(MailRefused::TooMuchClues);
            }
            if letter.text.chars().nth(MAX_CHARACTERS).is_some() {
                return Err(MailRefused::TooMuchCharacters);
            }
        }
        Ok(())
    }
}

impl fmt::Debug for ShipToAdmiralty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let ShipToAdmiralty::Submit {
            round,
            token,
            action,
            outbox,
        } = self;
        f.debug_struct("Submit")
            .field("round", round)
            .field("token", token)
            .field("action", action)
            .field("outbox", &outbox.len())
            .finish()
    }
}

impl Loggable for ShipToAdmiralty {
    fn kind(&self) -> &'static str {
        match self {
            ShipToAdmiralty::Submit { .. } => "Submit",
        }
    }

    fn fields(&self) -> Fields {
        let ShipToAdmiralty::Submit { action, .. } = self;
        let mut fields = Fields {
            action: Some(action.name()),
            ..Fields::default()
        };
        match *action {
            Action::Move { to } => fields.cell = Some((to.q, to.r)),
            Action::Moor { island } => fields.island = Some(island.0),
            Action::Bombard { target } => fields.other_ship = Some(target.0),
            Action::ProposeAlliance { to } => fields.other_ship = Some(to.0),
            Action::AcceptAlliance { proposer } => fields.other_ship = Some(proposer.0),
            Action::AskClue | Action::BreakAlliance | Action::Declare | Action::Hold => {}
        }
        fields
    }
}

/// # Admiralty-to-Ship messages
///
/// Messages sent by the Admiralty to a Ship during initialization, turn
/// processing, and game completion.
///
/// The map type `T` must implement [`Map`], [`Clone`], [`PartialEq`], and [`Send`].
/// This message type implements [`Send`].
///
/// `Debug` leaves out the weather seed of `Welcome` as a precaution, and its map to
/// keep the log readable and to avoid a `Debug` bound on `T`. It writes the number of
/// letters in `RoundResult` instead of their contents, because the Admiralty logs each
/// letter it relays once.
#[derive(PartialEq)]
pub enum AdmiraltyToShip<T: Map + Clone + PartialEq + Send> {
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
    /// The deadline is measured from the time this message is sent.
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

        /// Events the receiving Ship is allowed to observe.
        events: Vec<Event>,

        /// Letters received from other Ships during the round.
        inbox: Vec<Delivered>,

        /// Rejection reasons associated with invalid submissions or actions.
        rejected: Option<Rejection>,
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

impl<T: Map + Clone + PartialEq + Send> AdmiraltyToShip<T> {
    pub(crate) fn round(&self) -> Option<Round> {
        match self {
            AdmiraltyToShip::Welcome { .. } => None,
            AdmiraltyToShip::RoundOpen { round, .. }
            | AdmiraltyToShip::RoundResult { round, .. }
            | AdmiraltyToShip::GameOver { round, .. } => Some(*round),
        }
    }
}

impl<T: Map + Clone + PartialEq + Send> fmt::Debug for AdmiraltyToShip<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AdmiraltyToShip::Welcome {
                ship, roster, params, ..
            } => f
                .debug_struct("Welcome")
                .field("ship", ship)
                .field("roster", roster)
                .field("params", params)
                .finish_non_exhaustive(),
            AdmiraltyToShip::RoundOpen {
                round,
                deadline_ms,
                view,
                token,
            } => f
                .debug_struct("RoundOpen")
                .field("round", round)
                .field("deadline_ms", deadline_ms)
                .field("view", view)
                .field("token", token)
                .finish(),
            AdmiraltyToShip::RoundResult {
                round,
                events,
                inbox,
                rejected,
            } => f
                .debug_struct("RoundResult")
                .field("round", round)
                .field("events", events)
                .field("inbox", &inbox.len())
                .field("rejected", rejected)
                .finish(),
            AdmiraltyToShip::GameOver { round, reason, outcome } => f
                .debug_struct("GameOver")
                .field("round", round)
                .field("reason", reason)
                .field("outcome", outcome)
                .finish(),
        }
    }
}

impl<T: Map + Clone + PartialEq + Send> Loggable for AdmiraltyToShip<T> {
    fn kind(&self) -> &'static str {
        match self {
            AdmiraltyToShip::Welcome { .. } => "Welcome",
            AdmiraltyToShip::RoundOpen { .. } => "RoundOpen",
            AdmiraltyToShip::RoundResult { .. } => "RoundResult",
            AdmiraltyToShip::GameOver { .. } => "GameOver",
        }
    }

    fn fields(&self) -> Fields {
        match self {
            AdmiraltyToShip::RoundResult { rejected, .. } => Fields {
                rejection: rejected.map(rejection_name),
                ..Fields::default()
            },
            AdmiraltyToShip::GameOver { reason, .. } => Fields {
                reason: Some(reason.name()),
                ..Fields::default()
            },
            AdmiraltyToShip::Welcome { .. } | AdmiraltyToShip::RoundOpen { .. } => Fields::default(),
        }
    }
}

fn rejection_name(rejection: Rejection) -> &'static str {
    match rejection {
        Rejection::NotANeighbour => "NotANeighbour",
        Rejection::OutsideArchipelago => "OutsideArchipelago",
        Rejection::CellIsLand => "CellIsLand",
        Rejection::CellOccupied => "CellOccupied",
        Rejection::AgainstTheWind => "AgainstTheWind",
        Rejection::NotMoored => "NotMoored",
        Rejection::OutOfRange => "OutOfRange",
        Rejection::NotVisible => "NotVisible",
        Rejection::AlreadyAllied { .. } => "AlreadyAllied",
        Rejection::NotAllied => "NotAllied",
        Rejection::TargetHasSunk => "TargetHasSunk",
        Rejection::NoBerth => "NoBerth",
        Rejection::NoSuchProposal => "NoSuchProposal",
        Rejection::IslandRefused => "IslandRefused",
        Rejection::MailRefused(TooMuchCharacters) => "MailRefused: TooMuchCharacters",
        Rejection::MailRefused(TooMuchClues) => "MailRefused: TooMuchClues",
        Rejection::MailRefused(TooMuchMessages) => "MailRefused: TooMuchMessages",
        Rejection::RoundError(WrongRound { .. }) => "RoundError: WrongRound",
        Rejection::RoundError(StaleToken) => "RoundError: StaleToken",
    }
}
