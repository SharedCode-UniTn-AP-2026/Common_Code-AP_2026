//! The suite's own [`Chart`]: an all-water sea with one fixed rule table.

use crate::{Chart, GenErrItem, GenError};
use clues::Clue;
use geometry::{Cell, DefaultMap, Map, Terrain};
use messages::messages::info_types::{Action, Outcome, ShipStanding};
use shared::{Params, Round, Seed, ShipId};
use std::collections::BTreeSet;
use std::fmt::Debug;
use views::{KeyedSource, Rejection, Report, ShipStatus, ShipView, SpectatorView};

/// The rules every scenario plays under:
///
/// - `Hold` is accepted and changes nothing;
/// - `Declare` is accepted, and the declaring Ship wins on its own cell;
/// - `Bombard` of an afloat Ship is accepted and sinks it; of a sunk Ship it is refused with
///   `TargetHasSunk`;
/// - `Move` is refused with `NotANeighbour`;
/// - every other action is refused with `NotMoored`;
/// - any action of a sunk or unknown Ship is refused with `TargetHasSunk` (no `Rejection` names a
///   sunk actor);
/// - an afloat Ship sees every afloat Ship, wherever it is; a sunk Ship sees none.
///
/// The game ends on a winner, when all six Ships are sunk, or once the round counter passes
/// `round_cap`.
pub(crate) struct StubChart {
    params: Params,
    seed: Seed,
    map: DefaultMap,
    positions: [Cell; 6],
    sunk: [Option<Round>; 6],
    winner: Option<ShipId>,
    round: Round,
    applies: u64,
}

/// An action [`StubChart::validate`] accepted, stamped with the number of applies made so far.
#[derive(Debug)]
pub(crate) struct StubAction {
    ship: ShipId,
    action: Action,
    applies: u64,
}

/// The stub's map: every cell within `radius` is clear water.
///
/// # Errors
///
/// Returns the [`DefaultMap`] error when `radius` is too large.
pub(crate) fn stub_map(radius: u32) -> Result<DefaultMap, geometry::MapError> {
    DefaultMap::try_new(
        radius,
        Cell { q: 0, r: 0 }.disc(radius).map(|cell| (cell, Terrain::Clear)),
    )
}

/// The weather seed the stub derives from `seed`: never equal to it (**Protocol 5.2**).
pub(crate) fn stub_weather_seed(seed: Seed) -> Seed {
    !seed
}

impl StubChart {
    fn index(ship: ShipId) -> Option<usize> {
        let index = usize::from(ship.0);
        (index < 6).then_some(index)
    }

    fn afloat(&self, ship: ShipId) -> bool {
        Self::index(ship).is_some_and(|index| self.sunk[index].is_none())
    }

    fn ranking(&self) -> [ShipStanding; 6] {
        let mut ranking = ShipId::ALL.map(|ship| ShipStanding {
            ship,
            full_clues: 0,
            sunk_round: None,
        });
        for (standing, sunk) in ranking.iter_mut().zip(self.sunk) {
            standing.sunk_round = sunk;
        }
        ranking
    }

    fn afloat_positions(&self) -> [Option<Cell>; 6] {
        ShipId::ALL.map(|ship| self.afloat(ship).then(|| self.positions[usize::from(ship.0)]))
    }

    fn view(&self, index: usize) -> ShipView {
        let mut seen = [None; 6];
        let ship_status = if let Some(sunk_round) = self.sunk[index] {
            ShipStatus::Sunk {
                sunk_round,
                full_strength_clues_at_sinking: 0,
            }
        } else {
            seen = self.afloat_positions();
            ShipStatus::Afloat {
                position: self.positions[index],
                hull: self.params.hull_strength,
                moored: false,
                ally: None,
                owned_clues: BTreeSet::<Clue>::new(),
            }
        };
        ShipView {
            ship_position: Box::new(PerShip(seen)),
            ship_status,
        }
    }
}

impl Chart for StubChart {
    type ValidatedAction = StubAction;

    #[cfg(feature = "concrete_map")]
    type ChartMap = DefaultMap;

    fn generate(seed: Seed, params: &Params) -> Result<Self, GenError> {
        // shortcut: no GenError variant fits "radius too large"; the suite's Params checks keep
        // the radius small, so this only happens with Params the suite refuses.
        let map = stub_map(params.archipelago_radius).map_err(|_| GenError::CantPlace { item: GenErrItem::Rock })?;
        Ok(Self {
            positions: map.corners(),
            map,
            params: *params,
            seed,
            sunk: [None; 6],
            winner: None,
            round: 1,
            applies: 0,
        })
    }

    fn validate(&self, ship: ShipId, action: &Action) -> Result<StubAction, Rejection> {
        if !self.afloat(ship) {
            return Err(Rejection::TargetHasSunk);
        }
        match *action {
            Action::Hold | Action::Declare => {}
            Action::Bombard { target } if self.afloat(target) => {}
            Action::Bombard { .. } => return Err(Rejection::TargetHasSunk),
            Action::Move { .. } => return Err(Rejection::NotANeighbour),
            _ => return Err(Rejection::NotMoored),
        }
        Ok(StubAction {
            ship,
            action: *action,
            applies: self.applies,
        })
    }

    /// # Panics
    ///
    /// Panics if another `apply` came between this action's `validate` and this call, which
    /// Protocol 7.2 and 8.1 forbid: the action may have gone stale.
    fn apply(&mut self, action: StubAction) {
        assert_eq!(
            action.applies, self.applies,
            "stub Chart: another apply came between this action's validate and its apply (Protocol 7.2, 8.1)"
        );
        self.applies += 1;
        match action.action {
            Action::Declare => self.winner = Some(action.ship),
            Action::Bombard { target } => {
                if let Some(index) = Self::index(target) {
                    self.sunk[index] = Some(self.round);
                }
            }
            _ => {}
        }
    }

    fn advance_round(&mut self) -> Vec<Report> {
        self.round += 1;
        Vec::new()
    }

    fn view_for(&self, ship: ShipId) -> Option<ShipView> {
        Self::index(ship).map(|index| self.view(index))
    }

    fn spectator_view(&self) -> SpectatorView {
        let mut views = [None, None, None, None, None, None];
        for (index, view) in views.iter_mut().enumerate() {
            *view = Some(self.view(index));
        }
        SpectatorView {
            ship_position: Box::new(PerShip(self.afloat_positions())),
            ship_views: Box::new(PerShip(views)),
            events: Vec::new(),
        }
    }

    fn outcome(&self) -> Option<Outcome> {
        if let Some(winner) = self.winner {
            let treasure = self.positions[usize::from(winner.0)];
            Some(Outcome::Declared { winner, treasure })
        } else if self.sunk.iter().all(Option::is_some) {
            Some(Outcome::AllSunk {
                ranking: self.ranking(),
            })
        } else if self.round > self.params.round_cap {
            Some(Outcome::RoundCap {
                ranking: self.ranking(),
            })
        } else {
            None
        }
    }

    fn params(&self) -> Params {
        self.params
    }

    fn map(&self) -> &impl Map {
        &self.map
    }

    #[cfg(feature = "concrete_map")]
    fn concrete_map(&self) -> DefaultMap {
        self.map.clone()
    }

    fn weather_seed(&self) -> Seed {
        stub_weather_seed(self.seed)
    }

    fn round(&self) -> Round {
        self.round
    }

    fn is_sunken(&self, ship_id: ShipId) -> bool {
        Self::index(ship_id).is_some_and(|index| self.sunk[index].is_some())
    }

    fn learn(&mut self, _to: ShipId, _clues: &[Clue]) {}
}

/// One optional value per Ship, in `ShipId` order.
#[derive(Debug)]
struct PerShip<T>([Option<T>; 6]);

impl<T: Debug + Send> KeyedSource for PerShip<T> {
    type Key = ShipId;
    type Value = Option<T>;

    fn iter(&self) -> Box<dyn Iterator<Item = (ShipId, &Option<T>)> + '_> {
        Box::new(ShipId::ALL.into_iter().zip(self.0.iter()))
    }

    /// # Panics
    ///
    /// Panics if `key` is not one of [`ShipId::ALL`].
    fn get(&self, key: ShipId) -> &Option<T> {
        &self.0[usize::from(key.0)]
    }
}
