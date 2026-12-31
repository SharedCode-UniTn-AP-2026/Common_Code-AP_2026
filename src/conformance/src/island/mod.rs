//! Conformance suite for the [`Island`] trait: run [`all`] on every Island.

mod probe;

use clues::{Axis, Bound, Clue};
use geometry::Cell;
use islandtrait::island::{Island, IslandInit, IslandResponse, MoorResponse};
use probe::Probe;
use rand::RngExt;
use rand::seq::{IndexedRandom, SliceRandom};
use shared::{Params, Round, ShipId};

/// Random games played for each kind of Clue and each set of [`Params`].
const GAMES: usize = 8;

/// Runs the whole conformance suite for an [`Island`] implementation.
///
/// Call it from a `#[test]` of the crate implementing the [`Island`]:
///
/// ```ignore
/// #[test]
/// fn conforms() {
///     ap_2026_common_code_conformance::island::all::<MyIsland>();
/// }
/// ```
///
/// The Island is called as a Chart would: one action per ship and round, then `round_advance`.
/// Passing means that, in every game played:
///
/// - `is_moored` follows `moor` and `leave_berth`, and an empty Island never answers `NoBerth`;
/// - every Clue given has the kind of the original and holds wherever the original does;
/// - once a ship got the original, and not before, `ask_clue` answers `NothingMore` and
///   `has_more_to_offer` is `false`;
/// - a wait told to a ship drops by one each round, never changes, and starts again after leaving;
/// - each of the six ships can get the original before the round cap;
/// - an optional service is `NotImplemented` always or never, and histories are true and well formed;
/// - the same init data and calls give the same answers, and read-only methods change nothing;
/// - calls that break a documented precondition do not panic.
///
/// Prices, berths, refusals and weakening are the Island's choice and are not judged.
///
/// Games are random on every run. When a check fails, the test output shows the init data of the
/// Island and the latest calls it got, with their answers.
///
/// # Panics
///
/// Panics at the first check that fails, or if the Island itself panics.
pub fn all<I: Island>() {
    random_games::<I>();
    sells_to_every_ship::<I>();
    leaving_restarts_the_wait::<I>();
    misuse_does_not_panic::<I>();
}

/// One random [`IslandInit`] for each kind of Clue, each Clue true of some cell of the map.
fn inits(params: Params) -> [IslandInit; 4] {
    let mut rng = rand::rng();
    let cells: Vec<Cell> = Cell { q: 0, r: 0 }.disc(params.archipelago_radius).collect();
    let mut cell = || *cells.choose(&mut rng).expect("a map has cells");

    let treasure = cell();
    let (near, far) = loop {
        let (a, b) = (cell(), cell());
        if a.distance(treasure) < b.distance(treasure) {
            break (a, b);
        }
    };
    let radius = far.distance(treasure);
    let axis = *[Axis::Q, Axis::R, Axis::S].choose(&mut rng).expect("not empty");
    let coordinate = match axis {
        Axis::Q => treasure.q,
        Axis::R => treasure.r,
        Axis::S => treasure.s(),
    };
    let bounds = [Bound::AtLeast(coordinate), Bound::AtMost(coordinate)];

    [
        Clue::Within { centre: far, radius },
        Clue::Beyond {
            centre: far,
            radius: rng.random_range(0..radius),
        },
        Clue::HalfPlane {
            axis,
            bound: *bounds.choose(&mut rng).expect("not empty"),
        },
        Clue::Nearer { a: near, b: far },
    ]
    .map(|clue| IslandInit {
        clue,
        seed: rng.random(),
        params,
    })
}

/// Plays random games of six ships, where [`Probe`] checks every answer.
///
/// **Main 10.1**: each game is replayed to check that the answers are the same, then replayed without
/// the read-only queries to check that these change nothing (**Protocol 13.5**).
fn random_games<I: Island>() {
    let small = Params::default()
        .with_archipelago_radius(6)
        .with_hull_strength(1)
        .with_round_cap(60);
    for params in [Params::default(), small] {
        for init in (0..GAMES).flat_map(|_| inits(params)) {
            let script = random_script(params.round_cap);
            let calls = play::<I>(init, &script, true);
            assert!(
                calls == play::<I>(init, &script, true),
                "the same init data and calls gave different answers: {init:?}"
            );
            assert!(
                calls == play::<I>(init, &script, false),
                "calling the read-only methods changed later answers: {init:?}"
            );
        }
    }
}

/// For each round, the order in which the ships act and a number from 0 to 9 that picks the action.
fn random_script(rounds: Round) -> Vec<[(ShipId, u8); 6]> {
    let mut rng = rand::rng();
    (0..rounds)
        .map(|_| {
            let mut turns = ShipId::ALL.map(|ship| (ship, rng.random_range(0..10)));
            turns.shuffle(&mut rng);
            turns
        })
        .collect()
}

/// Plays `script` on a new Island and returns every call with its answer.
fn play<I: Island>(init: IslandInit, script: &[[(ShipId, u8); 6]], observed: bool) -> Vec<String> {
    let mut probe = Probe::<I>::new(init, observed);
    for turns in script {
        for &(ship, pick) in turns {
            match (probe.moored.contains(&ship), pick) {
                (true, 0) => probe.leave(ship),
                (true, 1..=7) => {
                    probe.ask(ship);
                }
                (false, 0..=3) => {
                    probe.moor(ship);
                }
                _ => {}
            }
        }
        probe.advance();
    }
    std::mem::take(&mut probe.calls)
}

/// **Main 4.1**: every Island must sell before the round cap, to every ship, and a Clue is never used up.
///
/// Each ship first has a game to itself. Then all six come one after the other to one Island, in a
/// game six times as long. The spec does not say whether a refused ship should stay or come back
/// later, so one of the two must work. Panics if neither gives every ship the original by the last round.
fn sells_to_every_ship<I: Island>() {
    let params = Params::default();
    let check = |init: IslandInit, ships: &[ShipId]| {
        assert!(
            [false, true].iter().any(|&stay| all_buy::<I>(init, ships, stay)),
            "{ships:?}, in turn, did not all get the original clue before the round cap ({})",
            init.params.round_cap
        );
    };
    for init in inits(params) {
        for ship in ShipId::ALL {
            check(init, &[ship]);
        }
    }
    for init in inits(params.with_round_cap(params.round_cap * 6)) {
        check(init, &ShipId::ALL);
    }
}

/// Whether `ships`, one after the other, all get the original Clue by the last round.
///
/// A ship waits as long as it is told, and leaves and comes back after a weakened Clue. After a
/// refusal it asks again if `stay`, or else leaves and comes back.
fn all_buy<I: Island>(init: IslandInit, ships: &[ShipId], stay: bool) -> bool {
    let mut probe = Probe::<I>::new(init, true);
    for &ship in ships {
        let mut leaving = false;
        while !probe.served.contains(&ship) {
            if probe.round > init.params.round_cap {
                return false;
            }
            if leaving {
                probe.leave(ship);
                leaving = false;
            } else if probe.moored.contains(&ship) {
                leaving = match probe.ask(ship) {
                    IslandResponse::Wait(_) => false,
                    IslandResponse::Refused => !stay,
                    _ => true,
                };
            } else {
                probe.moor(ship);
            }
            probe.advance();
        }
        probe.leave(ship);
    }
    true
}

/// **Protocol 8.2**: a ship that leaves before the end of its wait starts a new one when it returns.
///
/// The new wait may have any price, so a lower one alone proves nothing. Panics only if, in every
/// game, for every length of stay and absence, the new wait is exactly the old one minus the rounds
/// spent moored, or minus all the rounds gone by. The second is fine if a ship that never came is
/// told the same: the Island then has opening hours, not a wait that kept running.
///
/// Needs a first wait of five rounds or more; an Island that never asks for one is not checked.
fn leaving_restarts_the_wait<I: Island>() {
    let [ship, stranger, ..] = ShipId::ALL;
    let (mut games, mut kept, mut kept_running) = (0, true, true);

    for init in (0..GAMES).flat_map(|_| inits(Params::default())) {
        let visits = [(1, 1), (2, 1), (1, 2)].map(|(stay, away)| {
            let (first, second) = waits_around_absence::<I>(init, ship, ship, stay, away)?;
            let control = waits_around_absence::<I>(init, ship, stranger, stay, away);
            Some((
                first.checked_sub(stay + 1) == Some(second),
                first.checked_sub(stay + away + 1) == Some(second) && control != Some((first, second)),
            ))
        });
        if let [Some(a), Some(b), Some(c)] = visits {
            games += 1;
            kept &= a.0 && b.0 && c.0;
            kept_running &= a.1 && b.1 && c.1;
        }
    }
    // An Island with random prices may match by chance in a game or two.
    if games >= 3 {
        assert!(
            !kept,
            "leaving must reset the wait, but the rounds already waited still count"
        );
        assert!(
            !kept_running,
            "leaving must reset the wait, but it keeps running while away"
        );
    }
}

/// The wait told to `ship`, and the one told to `next`, who moors `away` rounds after `ship` left.
/// In between, `ship` stays for `stay` rounds. A Clue given at once counts as a wait of 0.
///
/// `None` if the first wait is under five rounds, or if the Island turns away or refuses either ship.
fn waits_around_absence<I: Island>(
    init: IslandInit,
    ship: ShipId,
    next: ShipId,
    stay: u32,
    away: u32,
) -> Option<(u32, u32)> {
    let mut probe = Probe::<I>::new(init, true);
    let wait_told = |probe: &mut Probe<I>, ship| {
        if !probe.moor(ship) {
            return None;
        }
        probe.advance();
        match probe.ask(ship) {
            IslandResponse::Wait(rounds) => Some(rounds),
            IslandResponse::Respond(_) => Some(0),
            _ => None,
        }
    };

    let first = wait_told(&mut probe, ship).filter(|&rounds| rounds >= 5)?;
    (0..stay).for_each(|_| probe.advance());
    probe.leave(ship);
    (0..away).for_each(|_| probe.advance());
    Some((first, wait_told(&mut probe, next)?))
}

/// The docs of [`Island`]: breaking a precondition is a caller error and must not cause a panic.
///
/// Calls every method for ships that are not moored, moor twice or found no berth, and sends rounds
/// that repeat or go back. Ships outside the roster are not tried: no document says what they do.
fn misuse_does_not_panic<I: Island>() {
    let [ship, other, ..] = ShipId::ALL;
    for init in inits(Params::default()) {
        let mut island = I::new(init);
        if island.can_moor(ship) == MoorResponse::Accepted {
            island.moor(ship);
            island.leave_berth(other);
            assert!(
                island.is_moored(ship),
                "leave_berth({other:?}) took the berth of {ship:?}"
            );
        }

        let mut island = I::new(init);
        for round in [2, 9, 9, 3, 0] {
            for ship in ShipId::ALL {
                island.ask_clue(ship);
                island.repair_hull(ship);
                island.ask_history(ship);
                island.leave_berth(ship);
                island.moor(ship);
                island.moor(ship);
                island.ask_clue(ship);
            }
            island.round_advance(round);
            for ship in ShipId::ALL {
                island.can_moor(ship);
                island.is_moored(ship);
                island.remaining_wait(ship);
                island.has_more_to_offer(ship);
            }
            island.leave_berth(other);
            island.leave_berth(other);
        }
    }
}
