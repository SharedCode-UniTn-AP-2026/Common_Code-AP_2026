use super::helpers::{
    ALL_SHIPS, approach, clear_water, generate_with, hold_round, hull, moor, play_round, position, sail,
    sail_to_island, sea_with_open_rock, small_sea, treasure_candidates, universal_true_clue, wait_for_wind,
};
use crate::Chart;
use clues::Clue;
use geometry::{Cell, Map};
use islandtrait::island::IslandResponse;
use messages::messages::info_types::{Action, Outcome, ShipStanding};
use shared::{IslandId, Params, Round, ShipId};
use std::cmp::Reverse;
use std::collections::BTreeSet;
use views::{Event, ShipStatus};

/// Round cap used by the scenario where every ship holds.
const CAP: u32 = 5;

/// Checks [`Chart::outcome`] against **Main 6.6** and **Protocol 8**.
///
/// Passing guarantees that:
///
/// - a game where every ship holds has no outcome until the round cap is played, and then ends in
///   [`Outcome::RoundCap`] with all six ships tied on zero clues, afloat, and ordered by ascending
///   [`ShipId`];
/// - a game whose last ship sinks ends at once in [`Outcome::AllSunk`], with the round each sank in;
/// - ships are ranked by how many of the clues issued to the Islands they hold at full strength,
///   ties broken by identifier, a sunk ship keeping the count it had when it went down;
/// - the clues of all the Islands leave a single water cell, and declaring there wins.
///
/// Winning with a right `Declare` is checked by [`apply`](super::apply()).
///
/// # Panics
///
/// Panics if an outcome shows up too early or too late, if the final outcome or ranking is wrong,
/// if a legal action is rejected, if an Island never parts with its full clue, or if generation
/// keeps failing.
pub fn outcome<C: Chart>() {
    let (_, mut chart) = generate_with::<C>(&Params::default().with_round_cap(CAP));
    is_none_until_round_cap(&mut chart);
    ranks_tied_ships_by_id(&chart);
    ends_when_every_ship_has_sunk::<C>();
    ranks_by_full_clues_held::<C>();
    // Clues too loose may single out one cell by luck, so one sea proves little.
    for _ in 0..5 {
        clues_of_all_islands_lead_to_the_treasure::<C>();
    }
}

/// **Main 6.6**: the game ends when the round limit is reached, not before.
///
/// Plays [`CAP`] rounds where everyone holds. Panics if an outcome appears before the last round
/// has been played.
fn is_none_until_round_cap<C: Chart>(chart: &mut C) {
    for round in 1..=CAP {
        assert_eq!(chart.outcome(), None, "outcome before playing round {round}");
        hold_round(chart);
    }
}

/// **Main 6.6**: with no correct declaration, Ships are ranked by Clues held at full strength,
/// ties broken by identifier; **Protocol 8**: by ascending `ShipId`.
///
/// Expects `chart` to have just played its last round with everyone holding. Panics unless the
/// outcome is [`Outcome::RoundCap`] listing ships `0..6` in order, each with no clue and not sunk.
fn ranks_tied_ships_by_id<C: Chart>(chart: &C) {
    let Some(Outcome::RoundCap { ranking }) = chart.outcome() else {
        panic!("expected Outcome::RoundCap after round_cap");
    };
    for (standing, expected) in ranking.iter().zip(ALL_SHIPS) {
        assert_eq!(
            standing.ship, expected,
            "tied 0-clue ranking must break ties by ascending ShipId"
        );
        assert_eq!(standing.full_clues, 0, "{expected:?} was issued no clue");
        assert_eq!(standing.sunk_round, None, "{expected:?} never sank");
    }
}

/// **Main 6.6**: the game ends at once when no Ship is left afloat, and the ranking is computed as
/// at the round cap. **Protocol 8**: `sunk_round` is the round each Ship sank in.
///
/// The ships sink on a rock one after the other, highest identifier first, so that the order of
/// sinking is the reverse of the ranking. Panics if there is an outcome while a ship is afloat, or
/// unless the last sinking gives [`Outcome::AllSunk`] ranking the six by identifier, with no clue.
fn ends_when_every_ship_has_sunk<C: Chart>() {
    let (mut chart, rocks) = sea_with_open_rock::<C>(&small_sea());
    let mut expected = ALL_SHIPS.map(|ship| ShipStanding {
        ship,
        full_clues: 0,
        sunk_round: None,
    });

    for standing in expected.iter_mut().rev() {
        assert_eq!(chart.outcome(), None, "outcome while {:?} is afloat", standing.ship);
        standing.sunk_round = Some(sink_on_rock(&mut chart, standing.ship, &rocks));
    }
    assert_eq!(chart.outcome(), Some(Outcome::AllSunk { ranking: expected }));
}

/// Sinks `ship` by entering one of `rocks` twice, enough for the hull of [`small_sea`]
/// (**Main 2.2**), and returns the round it sank in.
///
/// Panics if the ship does not sink then, or if a legal action is rejected.
fn sink_on_rock<C: Chart>(chart: &mut C, ship: ShipId, rocks: &BTreeSet<Cell>) -> Round {
    let clear = clear_water(chart);
    let rock = sail(chart, ship, |cell| rocks.contains(&cell));
    sail(chart, ship, |cell| clear.contains(&cell));
    wait_for_wind(chart, ship, rock);
    let round = chart.round();
    play_round(chart, &[(ship, Action::Move { to: rock })]);
    assert!(chart.is_sunken(ship), "entering a rock twice must sink {ship:?}");
    round
}

/// **Main 6.6**: with no correct declaration, Ships are placed by how many of the Clues issued to
/// the Islands each holds at full strength, however it got them; ties go to the lower identifier.
/// Invented Clues count for nothing (**Main 10.5**), and a sunk Ship keeps the count it had when it
/// went down, although its Clues pass to its killer (**Main 5.6**).
///
/// Ship 5 collects the clue of both Islands. Ship 1 is sent one of them, twice, and is sunk by
/// ship 0, which inherits it. Ship 3 is sent a true clue nobody issued. Everyone then holds until
/// the round cap. Panics unless the outcome is [`Outcome::RoundCap`] with ship 5 first, then ships
/// 0 and 1 with one clue each, then the others with none, and unless the view of ship 1, if a sunk
/// ship has one, gives the same count.
fn ranks_by_full_clues_held<C: Chart>() {
    let [killer, victim, _, liar, _, collector] = ALL_SHIPS;
    let params = small_sea();
    let (_, mut chart) = generate_with::<C>(&params);
    let issued = collect_every_full_clue(&mut chart, collector);

    chart.learn(liar, &[universal_true_clue(params.archipelago_radius)]);
    chart.learn(victim, &issued[..1]);
    chart.learn(victim, &issued[..1]);
    approach(&mut chart, killer, victim);
    let mut sunk_round = chart.round();
    while hull(&chart, victim) > 0 {
        sunk_round = chart.round();
        play_round(&mut chart, &[(killer, Action::Bombard { target: victim })]);
    }
    while chart.round() < params.round_cap {
        hold_round(&mut chart);
    }
    assert_eq!(chart.outcome(), None, "outcome before playing the last round");
    hold_round(&mut chart);

    // Two Islands may hold the same clue, which then counts once.
    let collected = if issued[0] == issued[1] { 1 } else { 2 };
    let mut expected = ALL_SHIPS.map(|ship| ShipStanding {
        ship,
        full_clues: match ship {
            _ if ship == collector => collected,
            _ if ship == killer || ship == victim => 1,
            _ => 0,
        },
        sunk_round: (ship == victim).then_some(sunk_round),
    });
    expected.sort_by_key(|standing| (Reverse(standing.full_clues), standing.ship));
    assert_eq!(chart.outcome(), Some(Outcome::RoundCap { ranking: expected }));
    if let Some(view) = chart.view_for(victim) {
        let status = ShipStatus::Sunk {
            sunk_round,
            full_strength_clues_at_sinking: 1,
        };
        assert_eq!(view.ship_status, status, "{victim:?} sank holding one full clue");
    }
}

/// **Main 4.3** and **Main 10.5**: every Clue issued is true of the Treasure's cell (soundness), and
/// exactly one water cell satisfies all of them (sufficiency), so going to every Island finds the
/// Treasure. **Main 2.3** step 7: that cell is one the Treasure may be on.
///
/// The Treasure is never revealed, so the ship declares on the cell the clues leave. Panics unless
/// they leave exactly one, a legal one, and unless declaring there wins.
fn clues_of_all_islands_lead_to_the_treasure<C: Chart>() {
    let ship = ALL_SHIPS[0];
    let (_, mut chart) = generate_with::<C>(&small_sea());
    let clues = collect_every_full_clue(&mut chart, ship);
    let left: Vec<Cell> = chart
        .map()
        .water_cells()
        .filter(|&cell| clues.iter().all(|clue| clue.holds(cell)))
        .collect();
    let [treasure] = left[..] else {
        panic!("the clues of all the Islands must leave one water cell, but {clues:?} leave {left:?}");
    };

    assert!(
        treasure_candidates(&chart).contains(&treasure),
        "the Treasure may not be on {treasure:?}: it must be clear water away from land and corners"
    );

    sail(&mut chart, ship, |cell| cell == treasure);
    // Declares last: after a right declaration no other action is processed (**Protocol 13.2**).
    let mut actions = ALL_SHIPS.map(|id| (id, Action::Hold));
    actions.reverse();
    actions[5] = (ship, Action::Declare);
    play_round(&mut chart, &actions);
    assert_eq!(
        chart.outcome(),
        Some(Outcome::Declared { winner: ship, treasure }),
        "the only cell left by true clues must hold the Treasure"
    );
}

/// Has `ship` collect the full clue of every Island, in order of [`IslandId`], and return to the cell
/// it started from.
///
/// Meant for a ship on its corner: one left beside an Island may plug the only strait to another
/// ship, while a corner is never on the only way through, since its three neighbours are clear water
/// (**Main 2.3**) and touch one another. Panics as [`collect_full_clue`] does.
fn collect_every_full_clue<C: Chart>(chart: &mut C, ship: ShipId) -> Vec<Clue> {
    let home = position(chart, ship);
    let clues = (0..chart.params().island_count)
        .map(|id| collect_full_clue(chart, ship, IslandId(id)))
        .collect();
    sail(chart, ship, |cell| cell == home);
    clues
}

/// Has `ship` visit `island` until it holds the clue of the Island at full strength, and returns
/// that clue: the last one given before the Island answers [`IslandResponse::NothingMore`].
///
/// **Main 4.1**: a Ship that keeps coming back and waits as long as it is asked must get the full
/// Clue in the end. No number is given, so each of seven visits lasts twice as long as the one
/// before, up to 1600 rounds. Panics if that is not enough, or if a legal action is rejected.
fn collect_full_clue<C: Chart>(chart: &mut C, ship: ShipId, island: IslandId) -> Clue {
    let clear = clear_water(chart);
    let mut last = None;

    for visit in 0..7 {
        let berth = sail_to_island(chart, ship, island);
        moor(chart, ship, island);
        for _ in 0..25 << visit {
            for report in play_round(chart, &[(ship, Action::AskClue)]) {
                match (report.event, last) {
                    (
                        Event::Answered {
                            answer: IslandResponse::Respond(clue),
                            ..
                        },
                        _,
                    ) => last = Some(clue),
                    (
                        Event::Answered {
                            answer: IslandResponse::NothingMore,
                            ..
                        },
                        Some(clue),
                    ) => return clue,
                    _ => {}
                }
            }
        }
        sail(chart, ship, |cell| cell != berth && clear.contains(&cell));
    }
    panic!("{island:?} never gave its full clue to {ship:?}");
}
