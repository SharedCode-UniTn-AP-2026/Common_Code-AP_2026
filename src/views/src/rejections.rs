//! Reasons why a ship action or message was rejected during round resolution.

use shared::{Round, ShipId};

/// Reason why messages sent by a ship were refused.
///
/// Referenced by [`Rejection::MailRefused`] when the ship violates the
/// messaging rules of the game. Raised by Admiralty.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MailRefused {
    /// The message exceeds the maximum number of characters allowed.
    TooMuchCharacters,
    /// The message carries more clues than allowed.
    TooMuchClues,
    /// The ship exceeded the per-round message limit.
    TooMuchMessages,
}

/// Reason why a ship action failed round number or token.
///
/// Referenced by [`Rejection::RoundError`] when the command does not match the
/// state of the round currently being resolved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoundError {
    /// The command was submitted for a round other than the currently open round.
    WrongRound {
        /// Identifier of the round currently open for submissions.
        open: Round,
    },
    /// The authentication or turn token supplied by the admiralty is expired or invalid.
    StaleToken,
}

/// Reason why a ship action was rejected during round resolution.
///
/// Variants are partitioned into two responsibilities:
/// - **Chart-level rejections** ([`Rejection::NotANeighbour`] through
///   [`Rejection::IslandRefused`]), produced when a ship attempts an invalid
///   movement, combat, sensing, mooring, or alliance action.
/// - **Admiralty-level rejections** ([`Rejection::MailRefused`] through
///   [`Rejection::RoundError`]), produced when a ship violates messaging, or round-synchronization rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rejection {
    /// The destination cell is not adjacent to the ship's current cell.
    NotANeighbour,
    /// The target cell lies outside the playable archipelago boundaries.
    OutsideArchipelago,
    /// The destination cell is land rather than water.
    CellIsLand,
    /// Another ship already occupies the destination cell.
    CellOccupied,
    /// The requested movement violates the wind direction constraint.
    AgainstTheWind,
    /// The action requires the ship to be moored at an island, but the ship is not.
    NotMoored,
    /// The target Ship to bombard exceeds the `bombard_range`.
    OutOfRange,
    /// The target lies outside the ship visibility.
    NotVisible,
    /// The ship attempted to form an alliance while already allied with another ship.
    AlreadyAllied {
        /// Identifier of the ship's current ally.
        with: ShipId,
    },
    /// The action requires an active alliance, but the ship currently has no ally.
    NotAllied,
    /// The target ship has already sunk and cannot be targeted.
    TargetHasSunk,
    /// The island has no free mooring berths available.
    NoBerth,
    /// No pending proposal matches the ship's action.
    NoSuchProposal,
    /// The island refused the ship's request (whether to `Moor` or `AskClue`).
    IslandRefused,
    /// The ship's message was refused (see [`MailRefused`] for the possible causes).
    MailRefused(MailRefused),
    /// The ship's action failed round synchronization
    /// (see [`RoundError`] for the possible causes).
    RoundError(RoundError),
}
