use clues::Clue;
use geometry::Cell;
use islandtrait::island::IslandResponse;
use shared::{IslandId, Round, ShipId};
use std::collections::{BTreeMap, BTreeSet};

/// Report and Event as they are taken from the protocol
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    /// Ships the event was forwarded to.
    pub to: BTreeSet<ShipId>,
    /// Description of what happened.
    pub event: Event,
}

#[allow(missing_docs)]
/// What an approved action may cause
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Fired {
        by: ShipId,
        target: ShipId,
    },
    Hit {
        target: ShipId,
        hull_left: u32,
    },
    Missed {
        target: ShipId,
    },
    StruckRock {
        ship: ShipId,
    },
    /// ‘None‘: sunk on a rock, so nobody inherits its Clues.
    Sunk {
        ship: ShipId,
        by: Option<ShipId>,
    },
    Inherited {
        from: ShipId,
        clues: BTreeSet<Clue>,
    },
    Moored {
        island: IslandId,
    },
    Repaired {
        island: IslandId,
        hull: u32,
    },
    Visitors {
        island: IslandId,
        visits: BTreeMap<ShipId, Vec<Round>>,
    },
    Answered {
        island: IslandId,
        answer: IslandResponse,
    },
    AllianceProposed {
        proposer: ShipId,
        receiver: ShipId,
    },
    AllianceFormed {
        proposer: ShipId,
        accepter: ShipId,
    },
    /// Only from ‘BreakAlliance‘: an alliance that ends because a Ship sank is not
    /// announced, or everybody would learn of that sinking.
    AllianceBroken {
        by: ShipId,
        with: ShipId,
    },
    Declared {
        ship: ShipId,
        cell: Cell,
    },
}
