use messages::messages::info_types::{Action, Letter};
use shared::{Params, Round, Seed, ShipId, TurnMode};

/// What happened in one game, enough to replay it (**Protocol 12.4**).
///
/// Provisional: the Protocol names a game record but gives it no type, so the conformance suite
/// defines this one until the Working Group adopts one.
///
/// `turns` holds one [`Turn`] per afloat Ship per round, in the order the actions were finalized.
/// A Ship that missed the deadline, or whose submission was rejected, is recorded as
/// [`Action::Hold`] with no letters (**Protocol 7.2, 11.1**). In the round that ends the game, only
/// the submissions processed before the ending `apply` are recorded. No token is stored.
///
/// The record holds the generation seed and the turn mode, which a component must never log
/// (**Protocol 12.2**): do not pass it to the logging crate.
#[non_exhaustive]
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct GameRecord {
    /// The seed the Chart was generated from.
    pub seed: Seed,
    /// The parameters of the game.
    pub params: Params,
    /// The turn mode the game was played in.
    pub mode: TurnMode,
    /// Every finalized turn, in order.
    pub turns: Vec<Turn>,
}

impl GameRecord {
    /// Starts an empty record for a game with these inputs.
    #[must_use]
    pub fn new(seed: Seed, params: Params, mode: TurnMode) -> Self {
        Self {
            seed,
            params,
            mode,
            turns: Vec::new(),
        }
    }

    /// Appends the next finalized turn.
    pub fn push(&mut self, turn: Turn) {
        self.turns.push(turn);
    }
}

/// One Ship's finalized action in one round, with the letters it sent.
#[non_exhaustive]
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Turn {
    /// The round the action was played in.
    pub round: Round,
    /// The Ship that played it.
    pub ship: ShipId,
    /// The action that was applied, or [`Action::Hold`].
    pub action: Action,
    /// The letters relayed with it; empty for a `Hold` that replaced a missed or rejected turn.
    pub letters: Vec<Letter>,
}

impl Turn {
    /// Builds a turn.
    #[must_use]
    pub fn new(round: Round, ship: ShipId, action: Action, letters: Vec<Letter>) -> Self {
        Self {
            round,
            ship,
            action,
            letters,
        }
    }
}
