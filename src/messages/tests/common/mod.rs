use std::{collections::BTreeSet, fmt::Debug};

use ap_2026_common_code_messages::harness_prelude::*;
use geometry::{Cell, DefaultMap};
use shared::{Round, ShipId, TurnMode, TurnToken};
use views::{EntityId, KeyedSource, ShipStatus, ShipView, SpectatorView};

#[derive(Debug)]
pub struct ArraySource<T, const N: usize> {
    entries: [Option<T>; N],
}

impl<T, const N: usize> ArraySource<T, N> {
    /// Builds a source whose entry `i` is keyed by `ShipId(i)`.
    pub fn new(entries: [Option<T>; N]) -> Self {
        Self { entries }
    }
}

impl<T: Debug + Send, const N: usize> KeyedSource for ArraySource<T, N> {
    type Key = ShipId;
    type Value = Option<T>;

    /// Iterates over all entries in ascending [`ShipId`] order.
    ///
    /// # Panics
    ///
    /// Panics when consumed if `N > 256`, because an index above `255` cannot
    /// be converted to a [`ShipId`].
    fn iter(&self) -> Box<dyn Iterator<Item = (ShipId, &Option<T>)> + '_> {
        Box::new(self.entries.iter().enumerate().map(|(index, value)| {
            // Here we use u8 because the official implementation of ShipId is u8.
            let id = u8::try_from(index).expect("test source has at most 256 entries");
            (ShipId(id), value)
        }))
    }

    /// Returns the entry stored at `key`.
    ///
    /// # Panics
    ///
    /// Panics if `key.index() >= N`.
    fn get(&self, key: ShipId) -> &Option<T> {
        &self.entries[key.index()]
    }
}

pub fn new_spectatorview() -> SpectatorView {
    SpectatorView {
        ship_position: Box::new(ArraySource::new([Some(Cell { q: 0, r: 0 }), None])),
        ship_views: Box::new(ArraySource::<ShipView, 0>::new([])),
        events: vec![],
    }
}

#[allow(dead_code)]
pub fn new_shipview() -> ShipView {
    ShipView {
        ship_position: Box::new(ArraySource::new([Some(Cell { q: 1, r: 0 }), Some(Cell { q: 0, r: 1 })])),
        ship_status: ShipStatus::Afloat {
            position: Cell { q: 0, r: 0 },
            hull: 5,
            moored: false,
            ally: None,
            owned_clues: BTreeSet::new(),
        },
    }
}

#[allow(dead_code)]
pub fn new_admiralty_to_ship() -> AdmiraltyToShip<DefaultMap> {
    AdmiraltyToShip::GameOver {
        round: 1,
        reason: EndReason::Declared,
        outcome: Some(Outcome::Declared {
            winner: ShipId { 0: 0 },
            treasure: Cell { q: 1, r: 1 },
        }),
    }
}

#[allow(dead_code)]
pub fn new_admiralty_to_ship_unclonable() -> AdmiraltyToShip<DefaultMap> {
    AdmiraltyToShip::RoundOpen {
        round: 1,
        deadline_ms: 1,
        view: new_shipview(),
        token: TurnToken::new(1),
    }
}

#[allow(dead_code)]
pub fn new_ship_to_admiralty() -> ShipToAdmiralty {
    ShipToAdmiralty::Submit {
        round: 1,
        token: TurnToken::new(1),
        action: Action::Hold,
        outbox: vec![],
    }
}

#[allow(dead_code)]
pub fn new_admiralty_to_cartographer() -> AdmiraltyToCartographer {
    AdmiraltyToCartographer::State {
        round: 1,
        state: new_spectatorview(),
        events: vec![],
        mode: TurnMode::Sequential,
        letters: vec![],
    }
}

#[allow(dead_code)]
pub fn new_cartographer_to_admiralty() -> CartographerToAdmiralty {
    CartographerToAdmiralty::Pause
}

#[allow(dead_code)]
pub fn assert_thread_safe<T: Send + Sync>() {}

#[allow(dead_code)]
pub fn assert_send<T: Send>() {}

#[allow(dead_code)]
pub fn assert_sync<T: Sync>() {}

#[allow(dead_code)]
pub fn round_open(round: Round, deadline_ms: u32) -> AdmiraltyToShip<DefaultMap> {
    AdmiraltyToShip::RoundOpen {
        round,
        deadline_ms,
        view: new_shipview(),
        token: TurnToken::new(u64::from(round)),
    }
}

#[allow(dead_code)]
pub fn submit(round: Round, nonce: u64) -> ShipToAdmiralty {
    ShipToAdmiralty::Submit {
        round,
        token: TurnToken::new(nonce),
        action: Action::Hold,
        outbox: vec![],
    }
}
