use super::helpers::{
    ALL_SHIPS, Observed, act, actual_positions, approach, generate_with, hold_round, hull, is_upwind, play_round,
    position, sail, sail_to_island, sea_with_open_rock, small_sea, wait_for_wind,
};
use crate::Chart;
use geometry::{Cell, Map, Terrain, visible};
use messages::messages::info_types::Action;
use shared::{IslandId, Params, ShipId};
use views::Rejection;

/// Within this many consecutive rounds the wind takes all six directions (**Main 2.4**).
const WIND_WINDOW: u32 = 60;

/// Checks [`Chart::validate`] against **Main 5.3** to **Main 5.7**, **Main 6.6**, **Main 7.5**,
/// **Main 10.3** and **Protocol 8.2**, on a fresh chart and in states reached by playing full
/// rounds.
///
/// Passing guarantees that:
///
/// - `Hold` and `Declare` are accepted for every ship afloat, also after a wrong declaration;
/// - a `Move` is judged by the four conditions of **Main 5.4**: neighbour, water inside the sea
///   (a rock included), wind, and free cell, the last as it stands when the action is judged;
/// - `Moor` is rejected for an island out of reach or unknown, never for want of a berth at an island
///   where nobody is moored, and `AskClue` is accepted only
///   while moored;
/// - `Bombard` needs a target that is another ship, visible, in range and afloat, ally or not;
/// - proposals, acceptances and breaks follow **Main 5.7**;
/// - a sunk ship can play nothing, and its cell is free;
/// - actions naming a ship or a cell that does not exist are rejected without panicking;
/// - validating, whatever the answer, changes nothing the Chart exposes (**Protocol 8.2**).
///
/// Where the spec names no [`Rejection`], or several apply at once, any rejection passes.
///
/// # Panics
///
/// Panics if `validate` accepts an illegal action, rejects a legal one, returns the wrong
/// [`Rejection`] or changes the state, or if no chart can be generated.
pub fn validate<C: Chart>() {
    let (_, mut chart) = generate_with::<C>(&Params::default());

    rejects_out_of_roster_ids_in_actions(&chart);
    rejects_actions_by_a_ship_that_does_not_exist(&chart);
    rejects_ask_clue_when_not_moored(&chart);
    rejects_break_alliance_when_not_allied(&chart);
    accepts_hold_and_declare(&chart);
    play_round(&mut chart, &ALL_SHIPS.map(|id| (id, Action::Declare)));
    accepts_hold_and_declare(&chart);

    judges_each_course_by_sea_and_wind::<C>();
    rejects_moves_to_cells_that_are_not_neighbours::<C>();
    rejects_moves_onto_occupied_cells::<C>();
    accepts_moves_onto_rocks::<C>();
    rejects_moves_onto_land_and_judges_mooring::<C>();
    empty_island_has_a_berth::<C>();
    judges_bombard_by_range::<C>();
    rejects_bombard_on_hidden_ships::<C>();
    judges_proposals::<C>();
    judges_allied_ships::<C>();
    rejects_actions_by_and_on_a_sunk_ship::<C>();
    leaves_the_state_untouched::<C>();
}

/// Panics unless `ship` may play `action` now.
#[track_caller]
fn assert_accepted<C: Chart>(chart: &C, ship: ShipId, action: Action) {
    let round = chart.round();
    if let Err(err) = chart.validate(ship, &action) {
        panic!("round {round}: {ship:?} must be able to play {action:?}, got {err:?}");
    }
}

/// Panics unless `action` is rejected for `ship`, whatever the reason.
#[track_caller]
fn assert_rejected<C: Chart>(chart: &C, ship: ShipId, action: Action) {
    let round = chart.round();
    assert!(
        chart.validate(ship, &action).is_err(),
        "round {round}: {action:?} by {ship:?} must be rejected"
    );
}

/// Panics unless `action` is rejected for `ship` with exactly `reason`.
#[track_caller]
fn assert_rejected_with<C: Chart>(chart: &C, ship: ShipId, action: Action, reason: Rejection) {
    let round = chart.round();
    assert_eq!(
        chart.validate(ship, &action).err(),
        Some(reason),
        "round {round}: wrong answer to {action:?} by {ship:?}"
    );
}

/// Sails `ship` to the nearest free clear-water cell accepted by `goal`, which is evaluated on the
/// chart as it is now, and returns that cell.
///
/// Panics as [`sail`] does.
fn sail_to_clear<C: Chart>(chart: &mut C, ship: ShipId, goal: impl Fn(&C, Cell) -> bool) -> Cell {
    let goals: Vec<Cell> = chart.map().clear_cells().filter(|&cell| goal(chart, cell)).collect();
    sail(chart, ship, |cell| goals.contains(&cell))
}

/// **Main 7.5** and **Main 10.3**: an action naming a Ship that does not exist is rejected, not
/// a reason to panic. The spec names no [`Rejection`] for it, so any rejection is accepted.
///
/// Panics unless `Bombard`, `ProposeAlliance` and `AcceptAlliance` naming `ShipId(6)` or
/// `ShipId(255)` are rejected.
fn rejects_out_of_roster_ids_in_actions<C: Chart>(chart: &C) {
    for unknown in [ShipId(6), ShipId(255)] {
        assert_rejected(chart, ShipId(0), Action::Bombard { target: unknown });
        assert_rejected(chart, ShipId(0), Action::ProposeAlliance { to: unknown });
        assert_rejected(chart, ShipId(0), Action::AcceptAlliance { proposer: unknown });
    }
}

/// **Main 10.3**: a reference to a Ship that does not exist is rejected, not a reason to panic. The
/// spec names no [`Rejection`] for it, so any rejection is accepted.
///
/// Panics unless `ShipId(6)` and `ShipId(255)` are refused every one of [`every_action`].
fn rejects_actions_by_a_ship_that_does_not_exist<C: Chart>(chart: &C) {
    for unknown in [ShipId(6), ShipId(255)] {
        rejects_every_action(chart, unknown, position(chart, ShipId(0)));
    }
}

/// **Main 5.3**: a Ship must be moored to ask an Island for a Clue.
///
/// Panics unless `AskClue` is rejected with [`Rejection::NotMoored`] for every ship.
fn rejects_ask_clue_when_not_moored<C: Chart>(chart: &C) {
    for id in ALL_SHIPS {
        assert_rejected_with(chart, id, Action::AskClue, Rejection::NotMoored);
    }
}

/// **Main 5.7**: breaking ends an alliance, so it needs one.
///
/// Panics unless `BreakAlliance` is rejected with [`Rejection::NotAllied`] for every ship.
fn rejects_break_alliance_when_not_allied<C: Chart>(chart: &C) {
    for id in ALL_SHIPS {
        assert_rejected_with(chart, id, Action::BreakAlliance, Rejection::NotAllied);
    }
}

/// **Main 5.3**: `Hold` does nothing and is always available; **Main 6.6**: a Ship may declare as
/// often as it likes.
///
/// Panics unless `Hold` and `Declare` are accepted for every ship.
fn accepts_hold_and_declare<C: Chart>(chart: &C) {
    for id in ALL_SHIPS {
        assert_accepted(chart, id, Action::Hold);
        assert_accepted(chart, id, Action::Declare);
    }
}

/// **Main 5.4** conditions 2 and 3, and **Main 2.4**: from its corner a Ship may take every course
/// that stays in the sea, except the one going directly into the wind of the current round.
///
/// The three neighbours of a corner inside the sea are free clear water (**Main 5.1**), so nothing
/// else can shut a course. Every ship holds for a whole [`WIND_WINDOW`], so each course is met both
/// open and shut. Panics if a course gets the wrong answer in any of those rounds.
fn judges_each_course_by_sea_and_wind<C: Chart>() {
    let (_, mut chart) = generate_with::<C>(&small_sea());
    for _ in 0..WIND_WINDOW {
        for id in ALL_SHIPS {
            let from = position(&chart, id);
            for to in from.neighbours() {
                let action = Action::Move { to };
                match (chart.map().contains(to), is_upwind(&chart, from, to)) {
                    (true, false) => assert_accepted(&chart, id, action),
                    (true, true) => assert_rejected_with(&chart, id, action, Rejection::AgainstTheWind),
                    (false, false) => assert_rejected_with(&chart, id, action, Rejection::OutsideArchipelago),
                    // Both reasons apply, and the spec does not say which one wins.
                    (false, true) => assert_rejected(&chart, id, action),
                }
            }
        }
        hold_round(&mut chart);
    }
}

/// **Main 5.4** condition 1: a Ship covers exactly one cell per round, never more and never none.
///
/// Panics unless, for every ship on its corner, a move to a free clear cell further than one cell
/// is rejected with [`Rejection::NotANeighbour`], and a move to its own cell or to a cell that does
/// not exist (**Main 7.5**, **Protocol 11.2**) is rejected for any reason.
fn rejects_moves_to_cells_that_are_not_neighbours<C: Chart>() {
    let (_, chart) = generate_with::<C>(&small_sea());
    let taken = ALL_SHIPS.map(|id| position(&chart, id));
    let nowhere = Cell {
        q: i32::MAX,
        r: i32::MAX,
    };

    for (id, from) in ALL_SHIPS.into_iter().zip(taken) {
        assert_rejected(&chart, id, Action::Move { to: from });
        assert_rejected(&chart, id, Action::Move { to: nowhere });

        for to in chart.map().clear_cells().filter(|cell| !taken.contains(cell)) {
            // Straight upwind a Chart may blame the wind instead, so those cells accept any reason.
            let steps = from.distance(to);
            let upwind = from.neighbours().into_iter().any(|next| {
                let (dq, dr) = (next.q - from.q, next.r - from.r);
                let steps = steps.cast_signed();
                is_upwind(&chart, from, next) && (to.q, to.r) == (from.q + dq * steps, from.r + dr * steps)
            });
            match (steps, upwind) {
                (0 | 1, _) => {}
                (_, true) => assert_rejected(&chart, id, Action::Move { to }),
                (_, false) => assert_rejected_with(&chart, id, Action::Move { to }, Rejection::NotANeighbour),
            }
        }
    }
}

/// **Main 5.4** condition 4: two Ships never share a cell, and legality is judged against the state
/// as it stands when the action is applied.
///
/// Ship 0 sails next to ship 1. Panics unless each is refused the other's cell with
/// [`Rejection::CellOccupied`], so they cannot trade places, and unless ship 0 may enter the cell of
/// ship 1 as soon as ship 1 has left it, in the same round.
fn rejects_moves_onto_occupied_cells<C: Chart>() {
    let (follower, leader) = (ShipId(0), ShipId(1));
    let (_, mut chart) = generate_with::<C>(&small_sea());
    approach(&mut chart, follower, leader);
    let behind = position(&chart, follower);
    let corner = position(&chart, leader);

    // The follower comes last: its course is still open for the check after the loop.
    for (ship, to) in [(leader, behind), (follower, corner)] {
        wait_for_wind(&mut chart, ship, to);
        assert_rejected_with(&chart, ship, Action::Move { to }, Rejection::CellOccupied);
    }

    let away = corner
        .neighbours()
        .into_iter()
        .find(|&to| to != behind && chart.map().contains(to) && !is_upwind(&chart, corner, to))
        .expect("a corner has three neighbours and the wind shuts at most one");
    act(&mut chart, leader, Action::Move { to: away });
    assert_accepted(&chart, follower, Action::Move { to: corner });
}

/// **Main 5.4** and **Main 2.2**: a rock is water, so sailing onto one is legal.
///
/// Ship 0 sails next to a rock and waits for the wind. Panics unless it may enter the rock.
fn accepts_moves_onto_rocks<C: Chart>() {
    let ship = ShipId(0);
    let (mut chart, rocks) = sea_with_open_rock::<C>(&small_sea());
    let beside = |rock: &Cell, cell: Cell| rock.distance(cell) == 1;

    let from = sail_to_clear(&mut chart, ship, |_, cell| rocks.iter().any(|rock| beside(rock, cell)));
    let rock = *rocks
        .iter()
        .find(|rock| beside(rock, from))
        .expect("the ship sailed next to a rock");
    wait_for_wind(&mut chart, ship, rock);
    assert_accepted(&chart, ship, Action::Move { to: rock });
}

/// **Main 5.4** condition 2: land cannot be entered; **Main 5.3**: a Ship moors at an adjacent
/// Island, and asks for a Clue only while moored; **Main 5.4**: a moored Ship that moves stops
/// being moored.
///
/// Ship 0 sails next to an island. Panics unless each land cell around it is refused with
/// [`Rejection::CellIsLand`], islands out of reach refuse mooring, and `AskClue` is rejected with
/// [`Rejection::NotMoored`] before mooring and after leaving.
///
/// Whether the island takes the ship is the island's choice. Only if it does, `AskClue` must be
/// accepted while moored: an answer, a refusal or a wait is never a rejection (**Main 5.3**).
fn rejects_moves_onto_land_and_judges_mooring<C: Chart>() {
    let ship = ShipId(0);
    let (_, mut chart) = generate_with::<C>(&small_sea());
    for id in ALL_SHIPS {
        rejects_moor_out_of_reach(&chart, id);
    }

    let berth = sail_to_clear(&mut chart, ship, |chart, cell| {
        cell.neighbours().into_iter().any(|next| chart.map().is_land(next))
    });
    rejects_moor_out_of_reach(&chart, ship);
    rejects_ask_clue_when_not_moored(&chart);

    let mut reachable = None;
    for to in berth.neighbours() {
        let terrain = chart.map().terrain(to);
        if let Some(Terrain::Island(island)) = terrain {
            reachable = Some(island);
            wait_for_wind(&mut chart, ship, to);
            assert_rejected_with(&chart, ship, Action::Move { to }, Rejection::CellIsLand);
        }
    }

    let island = reachable.expect("the only land of this sea is islands");
    let moor = Action::Moor { island };
    if chart.validate(ship, &moor).is_ok() {
        play_round(&mut chart, &[(ship, moor)]);
        assert_accepted(&chart, ship, Action::AskClue);
        sail_to_clear(&mut chart, ship, |_, cell| cell.distance(berth) == 1);
        rejects_ask_clue_when_not_moored(&chart);
    }
}

/// **Main 5.3** and **Main 7.5**: a `Moor` with no such Island in reach is rejected. The spec names
/// no [`Rejection`] for it, so any rejection is accepted.
///
/// Panics unless `Moor` is rejected for every [`IslandId`], existing or not, that has no cell next
/// to `ship`, or if `ship` is sunk.
fn rejects_moor_out_of_reach<C: Chart>(chart: &C, ship: ShipId) {
    let around = position(chart, ship).neighbours().map(|cell| chart.map().terrain(cell));
    for island in (0..=u8::MAX).map(IslandId) {
        if !around.contains(&Some(Terrain::Island(island))) {
            assert_rejected(chart, ship, Action::Moor { island });
        }
    }
}

/// **Protocol 11.1**: `IslandRefused` is an Island turning a Ship away; `NoBerth` is a full one.
///
/// An Island must serve every Ship in the end (**Main 4.1**), so it has at least one berth, which is
/// free while nobody is moored. Ship 0 waits next to each Island in turn, for a few rounds because an
/// Island may change its mind. Panics if `Moor` is refused with anything but
/// [`Rejection::IslandRefused`].
fn empty_island_has_a_berth<C: Chart>() {
    let ship = ShipId(0);
    let (_, mut chart) = generate_with::<C>(&small_sea());
    for island in (0..chart.params().island_count).map(IslandId) {
        sail_to_island(&mut chart, ship, island);
        for _ in 0..10 {
            if let Err(reason) = chart.validate(ship, &Action::Moor { island }) {
                let round = chart.round();
                assert_eq!(
                    reason,
                    Rejection::IslandRefused,
                    "round {round}: {island:?} is in reach of {ship:?} and nobody is moored there"
                );
            }
            hold_round(&mut chart);
        }
    }
}

/// **Main 5.5**: `Bombard` is legal when the target is visible and no further than `bombard_range`;
/// **Main 5.7**: there is no protection from an ally's guns.
///
/// The range is one cell. Two cells from a corner a clear cell always sees it, because the cells
/// between them touch the corner and are water, so there only the range is wrong. Panics unless:
///
/// - ships on their corners cannot fire on themselves nor on one another, for any reason;
/// - two cells apart both are rejected with [`Rejection::OutOfRange`];
/// - one cell apart both may fire, and still may once allied.
fn judges_bombard_by_range<C: Chart>() {
    let (hunter, prey) = (ShipId(0), ShipId(1));
    let duel = [(hunter, prey), (prey, hunter)];
    let (_, mut chart) = generate_with::<C>(&small_sea().with_bombard_range(1));
    for ship in ALL_SHIPS {
        for target in ALL_SHIPS {
            assert_rejected(&chart, ship, Action::Bombard { target });
        }
    }

    let corner = position(&chart, prey);
    sail_to_clear(&mut chart, hunter, |_, cell| cell.distance(corner) == 2);
    for (ship, target) in duel {
        assert_rejected_with(&chart, ship, Action::Bombard { target }, Rejection::OutOfRange);
    }

    approach(&mut chart, hunter, prey);
    for (ship, target) in duel {
        assert_accepted(&chart, ship, Action::Bombard { target });
    }

    play_round(&mut chart, &[(hunter, Action::ProposeAlliance { to: prey })]);
    play_round(&mut chart, &[(prey, Action::AcceptAlliance { proposer: hunter })]);
    for (ship, target) in duel {
        assert_accepted(&chart, ship, Action::Bombard { target });
    }
}

/// **Main 2.6** and **Main 5.5**: a Ship that cannot be seen cannot be fired upon, however close.
///
/// With guns that reach five cells, ship 0 sails to a clear cell where land hides a ship in range.
/// A sea with no such cell checks nothing. Panics unless both ships are refused the shot with
/// [`Rejection::NotVisible`].
fn rejects_bombard_on_hidden_ships<C: Chart>() {
    let ship = ShipId(0);
    let range = 5;
    let params = small_sea().with_vision_range(range).with_bombard_range(range);
    let (_, mut chart) = generate_with::<C>(&params);
    let hidden_from = |chart: &C, cell: Cell| {
        let positions = actual_positions(chart);
        ALL_SHIPS.into_iter().filter(|&id| id != ship).find(|id| {
            positions[id]
                .is_some_and(|there| there.distance(cell) <= range && !visible(chart.map(), cell, there, range))
        })
    };

    if !chart
        .map()
        .clear_cells()
        .any(|cell| hidden_from(&chart, cell).is_some())
    {
        return;
    }
    let cell = sail_to_clear(&mut chart, ship, |chart, cell| hidden_from(chart, cell).is_some());
    let target = hidden_from(&chart, cell).expect("the ship sailed where another one is hidden");
    assert_rejected_with(&chart, ship, Action::Bombard { target }, Rejection::NotVisible);
    assert_rejected_with(&chart, target, Action::Bombard { target: ship }, Rejection::NotVisible);
}

/// **Main 5.7**: a Ship has at most one outgoing proposal, a new one replaces the old one, and two
/// mutual proposals are not an alliance.
///
/// Each step below builds on the proposals of the step before. Panics unless an acceptance is legal
/// exactly for the target of a standing proposal, any other being rejected with
/// [`Rejection::NoSuchProposal`]; unless a proposal to oneself is rejected for any reason; and
/// unless `BreakAlliance` is still [`Rejection::NotAllied`] after two mutual proposals.
fn judges_proposals<C: Chart>() {
    let [suitor, first, second, bystander, ..] = ALL_SHIPS;
    let (_, mut chart) = generate_with::<C>(&small_sea());
    let accept = |proposer| Action::AcceptAlliance { proposer };

    for id in ALL_SHIPS {
        assert_rejected(&chart, id, Action::ProposeAlliance { to: id });
        for proposer in ALL_SHIPS.into_iter().filter(|&other| other != id) {
            assert_accepted(&chart, id, Action::ProposeAlliance { to: proposer });
            assert_rejected_with(&chart, id, accept(proposer), Rejection::NoSuchProposal);
        }
    }

    play_round(&mut chart, &[(suitor, Action::ProposeAlliance { to: first })]);
    assert_accepted(&chart, first, accept(suitor));
    assert_rejected_with(&chart, suitor, accept(first), Rejection::NoSuchProposal);
    assert_rejected_with(&chart, bystander, accept(suitor), Rejection::NoSuchProposal);

    play_round(&mut chart, &[(suitor, Action::ProposeAlliance { to: second })]);
    assert_accepted(&chart, second, accept(suitor));
    assert_rejected_with(&chart, first, accept(suitor), Rejection::NoSuchProposal);

    play_round(&mut chart, &[(second, Action::ProposeAlliance { to: suitor })]);
    rejects_break_alliance_when_not_allied(&chart);
    assert_accepted(&chart, suitor, accept(second));
    assert_accepted(&chart, second, accept(suitor));
}

/// **Main 5.7**: a Ship has at most one ally, either ally may break the alliance, and forming it
/// clears the proposal it came from.
///
/// Ship 0 proposes to ship 1, each is courted by a third ship, then ship 1 accepts.
/// Panics unless proposing to anyone else and accepting the third ship are rejected with
/// [`Rejection::AlreadyAllied`] naming the ally, and both allies may break. Ship 0 then breaks:
/// panics unless neither is allied, the old proposal cannot be accepted, and both may propose again.
fn judges_allied_ships<C: Chart>() {
    let [left, right, courts_left, courts_right, ..] = ALL_SHIPS;
    let pair = [(left, right, courts_left), (right, left, courts_right)];
    let (_, mut chart) = generate_with::<C>(&small_sea());
    play_round(
        &mut chart,
        &[
            (left, Action::ProposeAlliance { to: right }),
            (courts_left, Action::ProposeAlliance { to: left }),
            (courts_right, Action::ProposeAlliance { to: right }),
        ],
    );

    play_round(&mut chart, &[(right, Action::AcceptAlliance { proposer: left })]);
    for (ship, ally, proposer) in pair {
        let already_allied = Rejection::AlreadyAllied { with: ally };
        for to in ALL_SHIPS.into_iter().filter(|&to| to != ship) {
            assert_rejected_with(&chart, ship, Action::ProposeAlliance { to }, already_allied);
        }
        assert_rejected_with(&chart, ship, Action::AcceptAlliance { proposer }, already_allied);
        assert_accepted(&chart, ship, Action::BreakAlliance);
    }

    play_round(&mut chart, &[(left, Action::BreakAlliance)]);
    rejects_break_alliance_when_not_allied(&chart);
    for (ship, former, _) in pair {
        let accept = Action::AcceptAlliance { proposer: former };
        assert_rejected_with(&chart, ship, accept, Rejection::NoSuchProposal);
        assert_accepted(&chart, ship, Action::ProposeAlliance { to: former });
    }
}

/// **Main 5.6**: a Ship is out the instant the blow that empties its hull is applied. It takes no
/// further actions, its cell empties and its proposal is cleared (**Main 5.7**).
///
/// Ship 1 proposes to ship 2, then ship 0 sails next to it and fires until it sinks. Panics unless
/// every action of ship 1 is rejected both before and after that round closes, a shot at it is
/// rejected with [`Rejection::TargetHasSunk`], its proposal cannot be accepted, and its cell can be
/// entered.
fn rejects_actions_by_and_on_a_sunk_ship<C: Chart>() {
    let [killer, victim, courted, ..] = ALL_SHIPS;
    let fire = Action::Bombard { target: victim };
    let (_, mut chart) = generate_with::<C>(&small_sea());
    play_round(&mut chart, &[(victim, Action::ProposeAlliance { to: courted })]);
    approach(&mut chart, killer, victim);
    let grave = position(&chart, victim);

    let shots = hull(&chart, victim).div_ceil(chart.params().bombard_damage);
    for _ in 1..shots {
        play_round(&mut chart, &[(killer, fire)]);
    }
    act(&mut chart, killer, fire);
    rejects_every_action(&chart, victim, grave);

    for id in ALL_SHIPS.into_iter().filter(|&id| id != killer && id != victim) {
        act(&mut chart, id, Action::Hold);
    }
    chart.advance_round();
    rejects_every_action(&chart, victim, grave);
    assert_rejected_with(&chart, killer, fire, Rejection::TargetHasSunk);
    assert_rejected(&chart, courted, Action::AcceptAlliance { proposer: victim });

    wait_for_wind(&mut chart, killer, grave);
    assert_accepted(&chart, killer, Action::Move { to: grave });
}

/// One action of every kind and target a ship on `from` could name, legal or not: every neighbour,
/// its own cell, every ship and the islands of [`small_sea`] plus one that does not exist.
fn every_action(from: Cell) -> Vec<Action> {
    let mut actions = vec![
        Action::Hold,
        Action::Declare,
        Action::AskClue,
        Action::BreakAlliance,
        Action::Move { to: from },
    ];
    actions.extend(from.neighbours().map(|to| Action::Move { to }));
    actions.extend([0, 1, 255].map(|id| Action::Moor { island: IslandId(id) }));
    for id in ALL_SHIPS {
        actions.extend([
            Action::Bombard { target: id },
            Action::ProposeAlliance { to: id },
            Action::AcceptAlliance { proposer: id },
        ]);
    }
    actions
}

/// A Ship that is out of the game takes no action, not even `Hold`: one that sank (**Main 5.6**), or
/// one that never existed (**Main 10.3**).
///
/// Panics unless each of [`every_action`] from `cell` is rejected for `ship`.
fn rejects_every_action<C: Chart>(chart: &C, ship: ShipId, cell: Cell) {
    for action in every_action(cell) {
        assert_rejected(chart, ship, action);
    }
}

/// **Protocol 8.2** and **Protocol 11.1**: `validate` never mutates, so neither a rejected action
/// nor an accepted one that is never applied changes the state.
///
/// Ship 0 fires on ship 1, which proposes an alliance to it; then every ship validates each of
/// [`every_action`] and applies none. Panics if anything the Chart exposes differs afterwards, if
/// the standing proposal was lost, or if one that was only validated can be accepted.
fn leaves_the_state_untouched<C: Chart>() {
    let [hunter, prey, idle, bystander, ..] = ALL_SHIPS;
    let (_, mut chart) = generate_with::<C>(&small_sea());
    approach(&mut chart, hunter, prey);
    play_round(
        &mut chart,
        &[
            (hunter, Action::Bombard { target: prey }),
            (prey, Action::ProposeAlliance { to: hunter }),
        ],
    );

    let before = Observed::capture(&chart);
    for id in ALL_SHIPS {
        for action in every_action(position(&chart, id)) {
            let _ = chart.validate(id, &action);
        }
    }
    before.assert_same(&Observed::capture(&chart), "validating without applying");

    // Proposals are in no view, so they are observed through who may accept them.
    assert_accepted(&chart, hunter, Action::AcceptAlliance { proposer: prey });
    let never_proposed = Action::AcceptAlliance { proposer: idle };
    assert_rejected_with(&chart, bystander, never_proposed, Rejection::NoSuchProposal);
}
