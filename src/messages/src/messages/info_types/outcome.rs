use geometry::Cell;
use shared::{Round, ShipId};

/// # Final Ship standing
///
/// Records a Ship's position and status at the end of the game.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct ShipStanding {
    /// The identifier of the Ship.
    pub ship: ShipId,
    /// Number of clues the Ship has collected.
    pub full_clues: u8,
    /// Sinking round, or [`None`] if the Ship is still afloat when the game ends.
    pub sunk_round: Option<Round>,
}

/// # Game outcome
///
/// Represents how the game ended and, where applicable, the resulting winner
/// or final ranking.
#[non_exhaustive]
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Outcome {
    /// A Ship correctly declared the Treasure's cell.
    ///
    /// The winner and Treasure location are included.
    Declared {
        /// The identifier of the winning Ship.
        winner: ShipId,
        /// The cell where the Treasure was located.
        treasure: Cell,
    },
    /// The round limit was reached without a correct declaration.
    ///
    /// The final standings include the ranking and sinking round for each Ship.
    RoundCap {
        /// The final ranking of the Ships at the end of the game.
        ranking: [ShipStanding; 6],
    },
    /// Every Ship sank before a declaration or the round limit.
    ///
    /// The final standings include the ranking and sinking round for each Ship.
    AllSunk {
        /// The final ranking of the Ships at the end of the game.
        ranking: [ShipStanding; 6],
    },
}
