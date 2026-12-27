use super::helpers::{
    ALL_SHIPS, act, actual_positions, adjacent_island, ally, approach, clear_water, generate_with, hold_round, hull,
    is_moored, is_upwind, moor, owned_clues, play_round, position, sail, sail_to_island, sea_with_open_rock, small_sea,
    treasure_candidates, universal_true_clue, wait_for_wind,
};
use crate::Chart;
use clues::Clue;
use geometry::{Cell, Map, Terrain};
use islandtrait::island::IslandResponse;
use messages::messages::info_types::{Action, Outcome};
use shared::{IslandId, Params, Round, ShipId};
use std::collections::BTreeMap;
use views::{Event, ShipStatus};

/// Ship whose actions, or whose fate, the scenarios below follow.
const SHIP: ShipId = ShipId(0);
/// Ship that chases, follows or fires on [`SHIP`].
const RIVAL: ShipId = ShipId(1);
/// Ship that allies with [`SHIP`] and never leaves its corner.
const FRIEND: ShipId = ShipId(2);

/// Rounds a moored ship spends asking for a clue.
const ASKING_ROUNDS: u32 = 30;

/// Checks [`Chart::apply`] by playing every kind of [`Action`] through whole rounds, against
/// **Main 2.2**, **Main 4.1**, **Main 5.3** to **Main 5.7**, **Main 6.6** and **Protocol 8**.
///
/// Passing guarantees that:
///
/// - `Hold` leaves the round unchanged, and a wrong `Declare` does not end the game;
/// - `Move` takes the ship, and nobody else, to the named cell, which another ship may be leaving
///   in the same round;
/// - a rock costs [`Params::rock_damage`] on every entry and nothing else, and sinks a ship at
///   once, its clues going to nobody;
/// - `Bombard` damages the target alone; the killing blow sinks it at once, hands its clues to the
///   killer alone, ends its alliance and frees its cell;
/// - an accepted alliance is mutual, and breaking it frees both ships at once;
/// - `Moor` moors the ship where it is, `AskClue` never costs it a clue and records the one the
///   Island gives, and `Move` casts off;
/// - a berth is free again once the ship that held it leaves or sinks;
/// - a repair never lowers a hull nor lifts it over the hull strength, and is reported;
/// - `Declare` on the Treasure wins the game for the ship that played it.
///
/// Which actions are legal is checked by [`validate`](super::validate()), and the reports of a
/// round by [`advance_round`](super::advance_round()).
///
/// # Panics
///
/// Panics on the first of those properties that does not hold, if a legal action is rejected, if an
/// Island refuses a ship for half of a 10 000 round game, or if generation keeps failing.
pub fn apply<C: Chart>() {
    holding_does_not_advance_the_round::<C>();
    wrong_declare_does_not_end_the_game::<C>();
    move_changes_only_the_position_of_the_mover::<C>();
    ship_can_follow_another_into_the_cell_it_leaves::<C>();
    rock_damages_on_entry_only_and_can_sink::<C>();
    bombardment_damages_the_target_until_it_sinks::<C>();
    alliance_is_mutual_until_either_ally_breaks_it::<C>();
    island_visit_moors_answers_and_casts_off::<C>();
    islands_mend_hulls_up_to_the_hull_strength::<C>();
    berth_is_freed_by_leaving::<C>();
    berth_is_freed_by_sinking::<C>();
    declaring_on_the_treasure_wins::<C>();
}

/// Plays one round where `ship` plays `action` and then everybody else holds, running `check` twice:
/// as soon as the action is applied, and again once the round has closed. The text `check` receives
/// says which of the two it is.
///
/// Panics if `check` does, or if an action is rejected.
fn play_checking<C: Chart>(chart: &mut C, ship: ShipId, action: Action, check: impl Fn(&C, &str)) {
    act(chart, ship, action);
    check(chart, "as soon as the action is applied");
    for id in ALL_SHIPS {
        if id != ship && !chart.is_sunken(id) {
            act(chart, id, Action::Hold);
        }
    }
    chart.advance_round();
    check(chart, "once the round has closed");
}

/// Hull of every ship, `0` once sunk.
///
/// Panics if an afloat ship has no view.
fn hulls<C: Chart>(chart: &C) -> BTreeMap<ShipId, u32> {
    ALL_SHIPS.into_iter().map(|id| (id, hull(chart, id))).collect()
}

/// **Main 5.6**: a sunk Ship is out at once and its cell empties.
///
/// Panics unless `ship` is sunk, on no cell, and, if it still has a view, shown as sunk in `round`.
fn assert_sunk<C: Chart>(chart: &C, ship: ShipId, round: Round, when: &str) {
    assert!(
        chart.is_sunken(ship),
        "{ship:?} has no hull left and must be sunk {when}"
    );
    assert_eq!(
        actual_positions(chart)[&ship],
        None,
        "sunk {ship:?} must leave its cell {when}"
    );
    if let Some(view) = chart.view_for(ship) {
        assert!(
            matches!(view.ship_status, ShipStatus::Sunk { sunk_round, .. } if sunk_round == round),
            "{ship:?} sank in round {round}, but {when} its status is {:?}",
            view.ship_status
        );
    }
}

/// **Main 5.6**: the Clues of a sunk Ship go to its killer, or to nobody.
///
/// Panics unless `holder` holds `clue` and no other ship afloat does.
fn assert_only_holder<C: Chart>(chart: &C, clue: Clue, holder: Option<ShipId>, when: &str) {
    for id in ALL_SHIPS.into_iter().filter(|&id| !chart.is_sunken(id)) {
        assert_eq!(
            owned_clues(chart, id).contains(&clue),
            holder == Some(id),
            "the victim's clue must go to {holder:?}, wrong for {id:?} {when}"
        );
    }
}

/// **Protocol 8**: only `advance_round` advances the round number.
///
/// Panics if applying `Hold` for everyone changes the round.
fn holding_does_not_advance_the_round<C: Chart>() {
    let (_, mut chart) = generate_with::<C>(&Params::default());
    for id in ALL_SHIPS {
        act(&mut chart, id, Action::Hold);
    }
    assert_eq!(chart.round(), 1, "only advance_round may advance the round");
}

/// **Main 6.6**: a wrong declaration wastes a round and is announced, nothing more. A ship
/// declaring on its starting corner is always wrong, because the Treasure is never a corner
/// (**Main 2.3** step 7).
///
/// Panics if the game has an outcome after the declaration is applied or after the round closes
/// (**Protocol 8.2**: the end of the game is checked there).
fn wrong_declare_does_not_end_the_game<C: Chart>() {
    let (_, mut chart) = generate_with::<C>(&Params::default());
    play_checking(&mut chart, SHIP, Action::Declare, |chart, when| {
        assert_eq!(chart.outcome(), None, "a wrong Declare must not end the game {when}");
    });
}

/// **Main 5.4**: `Move` takes a Ship to the one cell it names. Every on-map neighbour of a corner
/// is clear water (**Main 2.3** steps 3-5), so the move costs no hull.
///
/// Panics unless, once the round closes, the mover is on that cell, every other ship is where it
/// was and every hull is unchanged.
fn move_changes_only_the_position_of_the_mover<C: Chart>() {
    let (_, mut chart) = generate_with::<C>(&small_sea());
    let mut positions = actual_positions(&chart);
    let hulls_before = hulls(&chart);
    let to = open_neighbour(&chart, position(&chart, SHIP));

    play_round(&mut chart, &[(SHIP, Action::Move { to })]);

    positions.insert(SHIP, Some(to));
    assert_eq!(
        actual_positions(&chart),
        positions,
        "only {SHIP:?} moves, and only to {to:?}"
    );
    assert_eq!(hulls(&chart), hulls_before, "sailing on clear water costs no hull");
}

/// A free clear water neighbour of `from` that the wind leaves open this round.
///
/// Panics if there is none. A corner has three clear neighbours and the wind shuts at most one
/// (**Main 5.1**), so a corner with at most one of them taken always has one.
fn open_neighbour<C: Chart>(chart: &C, from: Cell) -> Cell {
    let taken = actual_positions(chart);
    from.neighbours()
        .into_iter()
        .find(|&to| {
            chart.map().terrain(to) == Some(Terrain::Clear)
                && !is_upwind(chart, from, to)
                && taken.values().all(|&cell| cell != Some(to))
        })
        .unwrap_or_else(|| panic!("a ship on corner {from:?} must have an open neighbour"))
}

/// **Main 5.4** and **Main 6.4**: legality is judged as each action is applied, so a Ship may
/// follow another into the cell it leaves, if the leaver is applied first.
///
/// Panics if the follower is rejected, or if either ship is not on its new cell once the round
/// closes.
fn ship_can_follow_another_into_the_cell_it_leaves<C: Chart>() {
    let (_, mut chart) = generate_with::<C>(&small_sea());
    approach(&mut chart, RIVAL, SHIP);
    let left = position(&chart, SHIP);
    wait_for_wind(&mut chart, RIVAL, left);
    let to = open_neighbour(&chart, left);

    play_round(
        &mut chart,
        &[(SHIP, Action::Move { to }), (RIVAL, Action::Move { to: left })],
    );

    assert_eq!(position(&chart, SHIP), to, "the leader must have moved on");
    assert_eq!(
        position(&chart, RIVAL),
        left,
        "the follower must be on the cell just left"
    );
}

/// **Main 2.2**: a rock costs half the hull strength, rounded up, on every entry; staying and
/// leaving are free. **Main 5.6**: a hull that reaches zero on a rock sinks the Ship inside the
/// `apply` that moved it, and its Clues go to nobody.
///
/// Runs once with a hull of 3, where the second entry exceeds what is left, and once with a hull of
/// 10, where two entries empty it exactly. Panics if any step costs anything else, if the second entry does not sink the ship at once, or
/// if another ship gets its clue.
fn rock_damages_on_entry_only_and_can_sink<C: Chart>() {
    for hull_strength in [3, 10] {
        rock_damages_a_hull_of::<C>(hull_strength);
    }
}

/// One run of [`rock_damages_on_entry_only_and_can_sink`]. Panics as it does.
fn rock_damages_a_hull_of<C: Chart>(hull_strength: u32) {
    let params = small_sea().with_hull_strength(hull_strength);
    let (mut chart, rocks) = sea_with_open_rock::<C>(&params);
    let clear = clear_water(&chart);
    let mut expected = hulls(&chart);

    let rock = sail(&mut chart, SHIP, |cell| rocks.contains(&cell));
    expected.insert(SHIP, params.hull_strength - params.rock_damage());
    assert_eq!(
        hulls(&chart),
        expected,
        "entering a rock costs half the hull strength, once"
    );

    hold_round(&mut chart);
    assert_eq!(hulls(&chart), expected, "holding on a rock costs nothing");

    sail(&mut chart, SHIP, |cell| clear.contains(&cell));
    assert_eq!(hulls(&chart), expected, "leaving a rock costs nothing");

    let clue = universal_true_clue(params.archipelago_radius);
    chart.learn(SHIP, &[clue]);
    wait_for_wind(&mut chart, SHIP, rock);
    let round = chart.round();
    expected.insert(SHIP, 0);
    play_checking(&mut chart, SHIP, Action::Move { to: rock }, |chart, when| {
        assert_sunk(chart, SHIP, round, when);
        assert_only_holder(chart, clue, None, when);
        assert_eq!(hulls(chart), expected, "a rock damages only the ship on it {when}");
    });
}

/// **Main 5.5**: a shot costs the target `bombard_damage` and the shooter nothing but the round.
/// **Main 5.6**: the blow that empties the hull sinks the target inside `apply`; the killer, and
/// nobody else, receives its Clues, its alliance ends and its cell opens.
///
/// Runs once with a damage that empties the hull exactly and once with one that exceeds what is
/// left of it. Panics if a shot changes any other hull or position, or if the killing blow misses
/// one of those effects, either when applied or once the round closes.
fn bombardment_damages_the_target_until_it_sinks<C: Chart>() {
    for damage in [1, 2] {
        let params = small_sea().with_bombard_damage(damage);
        let (_, mut chart) = generate_with::<C>(&params);
        let clue = universal_true_clue(params.archipelago_radius);
        let fire = Action::Bombard { target: SHIP };

        chart.learn(SHIP, &[clue]);
        form_alliance(&mut chart, SHIP, FRIEND);
        approach(&mut chart, RIVAL, SHIP);
        let mut positions = actual_positions(&chart);
        let mut expected = hulls(&chart);

        while expected[&SHIP] > damage {
            play_round(&mut chart, &[(RIVAL, fire)]);
            expected.insert(SHIP, expected[&SHIP] - damage);
            assert_eq!(
                hulls(&chart),
                expected,
                "a shot costs its target {damage} and nobody else"
            );
            assert_eq!(actual_positions(&chart), positions, "a shot moves nobody");
        }

        let round = chart.round();
        let cell = position(&chart, SHIP);
        expected.insert(SHIP, 0);
        positions.insert(SHIP, None);
        play_checking(&mut chart, RIVAL, fire, |chart, when| {
            assert_sunk(chart, SHIP, round, when);
            assert_only_holder(chart, clue, Some(RIVAL), when);
            assert_eq!(ally(chart, FRIEND), None, "sinking ends the victim's alliance {when}");
            assert_eq!(
                hulls(chart),
                expected,
                "the killing blow damages only its target {when}"
            );
            assert_eq!(
                actual_positions(chart),
                positions,
                "the killing blow moves nobody {when}"
            );
        });

        wait_for_wind(&mut chart, RIVAL, cell);
        play_round(&mut chart, &[(RIVAL, Action::Move { to: cell })]);
        assert_eq!(position(&chart, RIVAL), cell, "a sunk ship leaves no wreck in its cell");
    }
}

/// Allies `proposer` and `accepter`: one proposes, and the other accepts a round later.
///
/// Panics if either action is rejected, or unless each ship then names the other as its ally
/// (**Main 5.7**: "if you are my ally, I am yours").
fn form_alliance<C: Chart>(chart: &mut C, proposer: ShipId, accepter: ShipId) {
    play_round(chart, &[(proposer, Action::ProposeAlliance { to: accepter })]);
    play_round(chart, &[(accepter, Action::AcceptAlliance { proposer })]);
    assert_eq!(ally(chart, proposer), Some(accepter), "the proposer must have an ally");
    assert_eq!(ally(chart, accepter), Some(proposer), "the accepter must have an ally");
}

/// **Main 5.7**: an alliance is mutual; breaking it is unilateral and immediate; forming it clears
/// the proposal it came from, so that proposal cannot be accepted again after the break.
///
/// The proposer breaks the first alliance and the accepter the second. Panics if an alliance is not
/// mutual, if either ship still has an ally after the break, or if the old proposal survives.
fn alliance_is_mutual_until_either_ally_breaks_it<C: Chart>() {
    let (_, mut chart) = generate_with::<C>(&small_sea());
    for breaker in [SHIP, FRIEND] {
        form_alliance(&mut chart, SHIP, FRIEND);
        play_checking(&mut chart, breaker, Action::BreakAlliance, |chart, when| {
            for id in [SHIP, FRIEND] {
                assert_eq!(ally(chart, id), None, "{breaker:?} broke the alliance of {id:?} {when}");
            }
        });
        assert!(
            chart
                .validate(FRIEND, &Action::AcceptAlliance { proposer: SHIP })
                .is_err(),
            "forming an alliance must clear the proposal it came from"
        );
    }
}

/// **Main 5.3** and **Main 5.4**: a Ship moors at an adjacent Island, asks it for a Clue, and casts
/// off simply by moving. **Main 4.1**: an Island never harms a Ship.
///
/// Panics if mooring moves or damages the ship or does not moor it, if the visit goes wrong as
/// [`ask_for_clues`] describes, or if the ship is still moored after moving.
fn island_visit_moors_answers_and_casts_off<C: Chart>() {
    let (_, mut chart) = generate_with::<C>(&small_sea());
    let clear = clear_water(&chart);
    let anchorages: BTreeMap<Cell, IslandId> = clear
        .iter()
        .filter_map(|&cell| Some((cell, adjacent_island(&chart, cell)?)))
        .collect();
    let berth = sail(&mut chart, SHIP, |cell| anchorages.contains_key(&cell));
    let hulls_before = hulls(&chart);

    moor(&mut chart, SHIP, anchorages[&berth]);
    assert!(is_moored(&chart, SHIP), "an accepted Moor must moor the ship");
    assert_eq!(position(&chart, SHIP), berth, "mooring must not move the ship");
    assert_eq!(hulls(&chart), hulls_before, "mooring must not damage any ship");

    ask_for_clues(&mut chart, SHIP);

    sail(&mut chart, SHIP, |cell| cell != berth && clear.contains(&cell));
    assert!(!is_moored(&chart, SHIP), "a ship that moves must cast off");
}

/// **Main 5.3**: an answer, a refusal and a wait are all legal results of `AskClue`. **Main 10.5**:
/// a Ship's Clue set never shrinks. A Clue the Island gives is the Ship's from then on
/// (**Main 3.2**).
///
/// The moored `ship` asks for [`ASKING_ROUNDS`] rounds. What the Island answers is its own business,
/// so nothing is assumed about it. Panics if `AskClue` is rejected, or if the ship loses a clue or
/// does not hold one it was given.
fn ask_for_clues<C: Chart>(chart: &mut C, ship: ShipId) {
    for _ in 0..ASKING_ROUNDS {
        let mut expected = owned_clues(chart, ship);
        for report in play_round(chart, &[(ship, Action::AskClue)]) {
            if let Event::Answered {
                answer: IslandResponse::Respond(clue),
                ..
            } = report.event
            {
                expected.insert(clue);
            }
        }
        assert!(
            owned_clues(chart, ship).is_superset(&expected),
            "{ship:?} must keep its clues and hold the one it was given: {expected:?}"
        );
    }
}

/// **Main 4.1**: an Island may mend a Ship but never harm one; **Main 10.5**: a hull never exceeds
/// hull strength; **Protocol 8.2**: the events are the only record of what happened.
///
/// Ship 1 fires on ship 0 once and goes home, then each of the two, one damaged and one sound, moors
/// at every Island. An Island need not offer repairs, so nothing is asked of one that does not.
/// Panics if mooring lowers a hull or lifts it over the hull strength, or if a hull rises without a
/// report to its ship.
fn islands_mend_hulls_up_to_the_hull_strength<C: Chart>() {
    let params = small_sea();
    let (_, mut chart) = generate_with::<C>(&params);
    let homes = actual_positions(&chart);
    approach(&mut chart, RIVAL, SHIP);
    play_round(&mut chart, &[(RIVAL, Action::Bombard { target: SHIP })]);
    sail(&mut chart, RIVAL, |cell| Some(cell) == homes[&RIVAL]);

    for island in (0..params.island_count).map(IslandId) {
        for ship in [SHIP, RIVAL] {
            sail_to_island(&mut chart, ship, island);
            let before = hull(&chart, ship);
            let reports = moor(&mut chart, ship, island);
            let after = hull(&chart, ship);

            assert!(
                (before..=params.hull_strength).contains(&after),
                "{island:?} took the hull of {ship:?} from {before} to {after}"
            );
            let told = reports
                .iter()
                .any(|report| matches!(report.event, Event::Repaired { .. }) && report.to.contains(&ship));
            assert!(after == before || told, "{ship:?} must be told {island:?} mended it");
            // A corner is never the only way through, so the other ship can always pass.
            sail(&mut chart, ship, |cell| Some(cell) == homes[&ship]);
        }
    }
}

/// **Main 5.4**: a Ship that moves is no longer moored, so its berth is free for the next one, and
/// **Main 4.1**: no Island may turn a Ship away forever.
///
/// The six ships moor at each Island and leave, one after the other. Panics if one of them can never
/// moor. An Island with more than five berths would hide a berth that is not freed.
fn berth_is_freed_by_leaving<C: Chart>() {
    let (_, mut chart) = generate_with::<C>(&small_sea());
    for island in (0..chart.params().island_count).map(IslandId) {
        for ship in ALL_SHIPS {
            let home = position(&chart, ship);
            sail_to_island(&mut chart, ship, island);
            moor(&mut chart, ship, island);
            sail(&mut chart, ship, |cell| cell == home);
        }
    }
}

/// **Main 5.6**: a sunk Ship leaves nothing behind, so its berth is free for the next one.
///
/// One shot empties a hull here, so that no repair can save the target. At one Island and then, in
/// a new sea, at the other, five ships moor one after the other, and ship 0 sinks each at its berth
/// and goes home. Panics if one of them can never moor. An Island with more than four berths would
/// hide a berth that is not freed.
fn berth_is_freed_by_sinking<C: Chart>() {
    let params = small_sea();
    let params = params.with_bombard_damage(params.hull_strength);
    let [killer, victims @ ..] = ALL_SHIPS;
    for island in (0..params.island_count).map(IslandId) {
        let (_, mut chart) = generate_with::<C>(&params);
        let home = position(&chart, killer);
        let clear = clear_water(&chart);
        for victim in victims {
            let berth = sail_to_island(&mut chart, victim, island);
            moor(&mut chart, victim, island);
            sail(&mut chart, killer, |cell| {
                clear.contains(&cell) && cell.distance(berth) == 1
            });
            play_round(&mut chart, &[(killer, Action::Bombard { target: victim })]);
            assert!(chart.is_sunken(victim), "one shot must sink {victim:?}");
            sail(&mut chart, killer, |cell| cell == home);
        }
    }
}

/// **Main 6.6**: a Ship wins by playing `Declare` on the cell that holds the Treasure.
///
/// The Treasure is never revealed, so the ship tries every cell **Main 2.3** step 7 allows, nearest
/// first. Panics if the game ends with anything but that ship winning on the cell it declared, or if
/// it is still going after the last cell.
fn declaring_on_the_treasure_wins<C: Chart>() {
    let (_, mut chart) = generate_with::<C>(&small_sea());
    let mut candidates = treasure_candidates(&chart);
    while !candidates.is_empty() {
        let treasure = sail(&mut chart, SHIP, |cell| candidates.contains(&cell));
        candidates.remove(&treasure);
        // Declares last: after a right declaration no other action is processed (**Protocol 13.2**).
        let mut actions = ALL_SHIPS.map(|id| (id, Action::Hold));
        actions.reverse();
        actions[5] = (SHIP, Action::Declare);
        play_round(&mut chart, &actions);
        if let Some(outcome) = chart.outcome() {
            assert_eq!(
                outcome,
                Outcome::Declared { winner: SHIP, treasure },
                "only a Declare on the Treasure may end this game"
            );
            return;
        }
    }
    panic!("{SHIP:?} declared on every cell that may hold the Treasure and never won");
}
