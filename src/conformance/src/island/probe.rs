use clues::Clue;
use geometry::Cell;
use islandtrait::island::{
    Island, IslandInit, IslandResponse, MoorResponse, OptionalServiceData, OptionalServiceResponse,
};
use shared::{Round, ShipId};
use std::any::type_name;
use std::collections::{BTreeMap, BTreeSet};
use std::mem::discriminant;

/// How many of the latest calls are printed when a check fails.
const CALLS_SHOWN: usize = 100;

/// An [`Island`] called the way a Chart calls it, with every answer checked against the calls so far.
///
/// Each property is asserted in the method that makes the call, so scenarios only choose the calls.
/// If a check fails or the Island panics, the init data and the latest calls are written to stderr.
pub struct Probe<I: Island> {
    island: I,
    init: IslandInit,
    /// Whether to query the read-only methods after every call.
    observed: bool,
    pub round: Round,
    /// Every call and its answer, except the queries of [`Probe::observe`].
    pub calls: Vec<String>,
    pub moored: BTreeSet<ShipId>,
    visits: BTreeMap<ShipId, Vec<Round>>,
    /// Ships that got the original Clue.
    pub served: BTreeSet<ShipId>,
    /// Rounds left of the wait each moored ship was told.
    waits: BTreeMap<ShipId, u32>,
    /// Whether each optional service exists, once known.
    services: BTreeMap<&'static str, bool>,
}

impl<I: Island> Probe<I> {
    pub fn new(init: IslandInit, observed: bool) -> Self {
        let probe = Self {
            island: I::new(init),
            init,
            observed,
            round: 1,
            calls: Vec::new(),
            moored: BTreeSet::new(),
            visits: BTreeMap::new(),
            served: BTreeSet::new(),
            waits: BTreeMap::new(),
            services: BTreeMap::new(),
        };
        probe.observe();
        probe
    }

    /// Moors `ship` if the Island takes it, then calls both optional services. Returns whether it moored.
    pub fn moor(&mut self, ship: ShipId) -> bool {
        let answer = self.can_moor(ship);
        self.log(format!("can_moor({ship:?}) -> {answer:?}"));
        if answer != MoorResponse::Accepted {
            return false;
        }

        self.log(format!("moor({ship:?})"));
        self.island.moor(ship);
        self.moored.insert(ship);
        self.visits.entry(ship).or_default().push(self.round);
        self.observe();

        let repair = self.island.repair_hull(ship);
        self.log(format!("repair_hull({ship:?}) -> {repair:?}"));
        self.check_service("repair_hull", &repair);

        let history = self.island.ask_history(ship);
        self.log(format!("ask_history({ship:?}) -> {history:?}"));
        self.check_service("ask_history", &history);
        if let OptionalServiceResponse::Accepted(history) = history {
            self.check_history(ship, &history);
        }
        self.observe();
        true
    }

    /// **Protocol 13.5**: `leave_berth` releases the berth; **Protocol 8.2**: leaving drops the wait.
    pub fn leave(&mut self, ship: ShipId) {
        self.log(format!("leave_berth({ship:?})"));
        self.island.leave_berth(ship);
        self.moored.remove(&ship);
        self.waits.remove(&ship);
        self.observe();
    }

    /// **Protocol 13.5**: what each [`IslandResponse`] means; **Protocol 8.2**: a wait keeps its price.
    pub fn ask(&mut self, ship: ShipId) -> IslandResponse {
        let answer = self.island.ask_clue(ship);
        self.log(format!("ask_clue({ship:?}) -> {answer:?}"));
        let left = self.waits.get(&ship).copied();

        if self.served.contains(&ship) {
            assert_eq!(
                answer,
                IslandResponse::NothingMore,
                "{ship:?} already has the original clue, and NothingMore is the only way to tell it"
            );
        }
        match answer {
            IslandResponse::Respond(clue) => {
                assert_eq!(
                    left.unwrap_or(0),
                    0,
                    "{ship:?} got a clue before the end of the wait it was told"
                );
                self.check_clue(clue);
                self.waits.remove(&ship);
                if clue == self.init.clue {
                    self.served.insert(ship);
                }
            }
            IslandResponse::Wait(rounds) => {
                if let Some(left) = left {
                    assert_eq!(
                        rounds, left,
                        "the wait told to {ship:?} must stay fixed until it is over"
                    );
                }
                self.waits.insert(ship, rounds);
            }
            IslandResponse::NothingMore => assert!(
                self.served.contains(&ship),
                "{ship:?} was told NothingMore but never got the original clue"
            ),
            _ => {}
        }
        self.observe();
        answer
    }

    /// **Protocol 8.2**: the round goes up, and every moored ship has waited one round more.
    pub fn advance(&mut self) {
        self.round += 1;
        self.log(format!("round_advance({})", self.round));
        self.island.round_advance(self.round);
        for left in self.waits.values_mut() {
            *left = left.saturating_sub(1);
        }
        self.observe();
    }

    fn log(&mut self, call: String) {
        self.calls.push(call);
    }

    /// **Main 4.1**: no Island may turn everybody away forever, so it has at least one berth.
    fn can_moor(&self, ship: ShipId) -> MoorResponse {
        let answer = self.island.can_moor(ship);
        assert!(
            !self.moored.is_empty() || answer != MoorResponse::NoBerth,
            "{ship:?} was told NoBerth while nobody is moored"
        );
        answer
    }

    /// **Protocol 13.5**: checks every read-only method, for every ship, against the calls so far.
    fn observe(&self) {
        if !self.observed {
            return;
        }
        for ship in ShipId::ALL {
            self.can_moor(ship);
            assert_eq!(
                self.island.is_moored(ship),
                self.moored.contains(&ship),
                "wrong is_moored({ship:?})"
            );
            assert_eq!(
                self.island.has_more_to_offer(ship),
                !self.served.contains(&ship),
                "has_more_to_offer({ship:?}) must be true until the ship gets the original clue, then false"
            );
            let remaining = self.island.remaining_wait(ship);
            if let Some(&left) = self.waits.get(&ship) {
                assert!(
                    remaining == Some(left) || (left == 0 && remaining.is_none()),
                    "remaining_wait({ship:?}) is {remaining:?}, but {left} rounds are left of the wait it was told"
                );
            }
        }
    }

    /// **Main 4.2** and **Main 10.5** (Weakening): an issued Clue has the kind of the original, and
    /// holds on every cell of the map where the original does.
    fn check_clue(&self, issued: Clue) {
        let original = self.init.clue;
        assert_eq!(
            discriminant(&issued),
            discriminant(&original),
            "{issued:?} is not of the same kind as the original {original:?}"
        );
        let lie = Cell { q: 0, r: 0 }
            .disc(self.init.params.archipelago_radius)
            .find(|&cell| original.holds(cell) && !issued.holds(cell));
        assert_eq!(
            lie, None,
            "{issued:?} is not a weakening of {original:?}: it rules out this cell"
        );
    }

    /// **Protocol 13.5**: `NotImplemented` means the Island never offers the service, to any ship.
    fn check_service<T: OptionalServiceData>(&mut self, name: &'static str, answer: &OptionalServiceResponse<T>) {
        let offered = !matches!(answer, OptionalServiceResponse::NotImplemented);
        assert_eq!(
            *self.services.entry(name).or_insert(offered),
            offered,
            "{name} must answer NotImplemented either always or never"
        );
    }

    /// **Main 4.1**: an Island never lies. The trait docs add that a history leaves out the requester
    /// and ships with nothing to tell, and that rounds ascend.
    fn check_history(&self, requester: ShipId, history: &BTreeMap<ShipId, Vec<Round>>) {
        assert!(
            !history.contains_key(&requester),
            "the history told to {requester:?} must not list {requester:?}"
        );
        for (ship, rounds) in history {
            assert!(
                !rounds.is_empty(),
                "{ship:?} has no visit to tell, so it must have no entry"
            );
            assert!(rounds.is_sorted(), "the visits of {ship:?} must be in ascending order");
            let real = self.visits.get(ship).map_or(&[][..], Vec::as_slice);
            assert!(
                rounds.iter().all(|round| real.contains(round)),
                "the history says {ship:?} moored in rounds {rounds:?}, but it moored in {real:?}"
            );
        }
    }
}

impl<I: Island> Drop for Probe<I> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            let skipped = self.calls.len().saturating_sub(CALLS_SHOWN);
            eprintln!("[conformance] {}::new({:?})", type_name::<I>(), self.init);
            eprintln!("[conformance] {skipped} earlier calls, then:");
            for call in &self.calls[skipped..] {
                eprintln!("[conformance]   {call}");
            }
        }
    }
}
