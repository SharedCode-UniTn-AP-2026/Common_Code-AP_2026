use super::helpers::{
    ALL_SHIPS, Observed, act, actual_positions, adjacent_island, ally, approach, assert_views_consistent, clear_water,
    generate_reported, generate_with, hold_round, is_moored, moor, owned_clues, play_round, position, sail,
    sail_to_island, sea_with_open_rock, small_sea, universal_true_clue, wait_for_wind,
};
use crate::Chart;
use geometry::{Cell, Map, visible};
use messages::messages::info_types::Action;
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};
use shared::{IslandId, Params, Round, ShipId};
use std::collections::{BTreeMap, BTreeSet};
use views::{Event, Report};

/// Rounds played by the scenario where every ship holds.
const HOLD_ROUNDS: u32 = 5;

/// Rounds played by the random game, unless it ends earlier.
const GAME_ROUNDS: u32 = 100;

/// Checks the reports of [`Chart::advance_round`] against **Main 5.5**, **Main 5.6**, **Main 5.7**
/// and **Main 6.6**, and whole games against **Main 10.1** and **Main 10.5**.
///
/// Every scenario plays full rounds: each action is validated and applied, then the round is
/// closed and its reports are read. Passing guarantees that:
///
/// - a round where every ship holds, or only proposes an alliance, tells nobody anything;
/// - a declaration, an alliance formed and an alliance broken are announced to all six ships;
/// - a shot is told to its target and to every ship that sees the target, directly or through an
///   ally, and its result to the shooter only;
/// - a kill is told to the killer, who alone is told of the clues it inherits, and the end of the
///   victim's alliance is not announced;
/// - striking a rock is told to the ship that struck it and to no ship that cannot see the rock,
///   and a ship sunk that way has no killer and no heir;
/// - mooring and the answer to `AskClue` are told to the ship concerned only;
/// - the visits an Island tells of are told to the moored ship only, and really happened;
/// - the spectator view holds the reports of the round just closed, and the views of the ships agree
///   with it, a sunk ship seeing nobody;
/// - over a game of random legal actions the state stays valid after every round, and replaying
///   the same actions from the same seed gives the same reports and the same observable state.
///
/// An event may be sent as one report or split over several: only who is told what is checked.
///
/// # Panics
///
/// Panics if any of the above does not hold, if an action used by the scenarios is rejected, if a
/// ship cannot reach its destination, if an Island refuses a berth for half of the round cap, or if
/// generation fails for every random seed tried.
pub fn advance_round<C: Chart>() {
    holding_tells_nobody_anything::<C>();
    wrong_declare_is_announced::<C>();
    alliances_are_announced::<C>();
    shot_is_told_to_those_who_see_the_target::<C>();
    kill_is_told_to_the_killer::<C>();
    rock_is_told_to_the_ship_and_has_no_killer::<C>();
    island_events_are_private::<C>();
    visits_told_are_true_and_private::<C>();
    random_game_is_valid_and_replayable::<C>();
}

/// **Main 5.5**: nothing crosses the fog besides what an action causes.
///
/// Plays [`HOLD_ROUNDS`] rounds where everyone holds. Panics if a ship is told anything, or if a
/// view disagrees with the real state after any round.
fn holding_tells_nobody_anything<C: Chart>() {
    let (_, mut chart) = generate_with::<C>(&Params::default().with_round_cap(HOLD_ROUNDS));
    for _ in 0..HOLD_ROUNDS {
        let reports = hold_round(&mut chart);
        assert_only_told(&reports, &[], "every ship held");
        assert_views_consistent(&chart);
    }
}

/// **Main 6.6**: a declaration is announced to every Ship, with the cell that was named.
///
/// Ship 0 declares on its corner, which is never the Treasure (**Main 2.3** step 7). Panics unless
/// all six ships are told of the declaration and its cell.
fn wrong_declare_is_announced<C: Chart>() {
    let (_, mut chart) = generate_with::<C>(&Params::default());
    let ship = ShipId(0);
    let cell = position(&chart, ship);

    let reports = play_round(&mut chart, &[(ship, Action::Declare)]);

    let declared = Event::Declared { ship, cell };
    assert_eq!(
        told(&reports, |event| *event == declared),
        BTreeSet::from(ALL_SHIPS),
        "{declared:?} must be announced to all six ships"
    );
}

/// **Main 5.7**: forming and breaking an alliance are announced to everybody; a proposal is not.
///
/// Ship 0 proposes to ship 1, then ship 1 accepts, then ship 0 breaks. Panics if anyone
/// is told anything in the first round, or if one of the six ships is not told of the alliance
/// formed in the second or broken in the third.
fn alliances_are_announced<C: Chart>() {
    let (_, mut chart) = generate_with::<C>(&small_sea());
    let [a, b] = [ShipId(0), ShipId(1)];

    let reports = play_round(&mut chart, &[(a, Action::ProposeAlliance { to: b })]);
    assert_only_told(&reports, &[], "a proposal alone announces nothing");

    let formed = Event::AllianceFormed {
        proposer: a,
        accepter: b,
    };
    let broken = Event::AllianceBroken { by: a, with: b };
    for (ship, action, announced) in [
        (b, Action::AcceptAlliance { proposer: a }, formed),
        (a, Action::BreakAlliance, broken),
    ] {
        let reports = play_round(&mut chart, &[(ship, action)]);
        assert_eq!(
            told(&reports, |event| *event == announced),
            BTreeSet::from(ALL_SHIPS),
            "{announced:?} must be announced to all six ships"
        );
    }
}

/// **Main 5.5**: the victim and whoever sees its cell learn who fired, the attacker learns the
/// result, and nobody else learns anything. **Main 5.7**: an ally's sight counts as one's own.
///
/// Ship 0 fires on ship 1 while ship 2 watches and ship 3, far away, is allied to ship 2. Whether
/// the shooter gets the `Fired` event too is not checked: the spec does not say. Panics if a ship
/// that sees the target is not told of the shot, if one that does not is told anything, or if the
/// hull left is not told to the shooter alone.
fn shot_is_told_to_those_who_see_the_target<C: Chart>() {
    let params = small_sea();
    let (_, mut chart) = generate_with::<C>(&params);
    let [shooter, target, onlooker, partner] = [ShipId(0), ShipId(1), ShipId(2), ShipId(3)];

    approach(&mut chart, shooter, target);
    // Two cells from a corner is always in sight of it, and the shooter cannot block the way there.
    let target_cell = position(&chart, target);
    sail(&mut chart, onlooker, |cell| cell.distance(target_cell) <= 2);
    play_round(&mut chart, &[(onlooker, Action::ProposeAlliance { to: partner })]);
    play_round(&mut chart, &[(partner, Action::AcceptAlliance { proposer: onlooker })]);

    let reports = play_round(&mut chart, &[(shooter, Action::Bombard { target })]);

    let fired = told(
        &reports,
        |event| matches!(event, Event::Fired { by, target: hit } if *by == shooter && *hit == target),
    );
    for id in ALL_SHIPS.into_iter().filter(|&id| id != shooter) {
        assert_eq!(
            fired.contains(&id),
            sees(&chart, id, target_cell),
            "{id:?} must be told of the shot if and only if it, or its ally, sees the target"
        );
    }
    assert_only_told(
        &reports,
        &[shooter, target, onlooker, partner],
        "the others cannot see the target",
    );

    let hit = Event::Hit {
        target,
        hull_left: params.hull_strength.saturating_sub(params.bombard_damage),
    };
    assert_eq!(
        told(&reports, |event| *event == hit),
        BTreeSet::from([shooter]),
        "{hit:?} must be told to the shooter only"
    );
    assert_eq!(
        told(&reports, |event| matches!(event, Event::Hit { .. })),
        BTreeSet::from([shooter]),
        "only the shooter may be told the result of its shot"
    );
}

/// **Main 5.6**: the killer receives the victim's entire stock of Clues, and the victim's alliance
/// ends; that end is not announced, or everybody would learn of the sinking (see [`Event`]).
///
/// Ship 0 sinks ship 1, which holds a clue and is allied to ship 2. Who else is told of the
/// sinking is not checked for ship 2, which saw the victim until it sank. Panics unless ship 0 is
/// told of the kill and is the only one told of the victim's clues, or if the end of the alliance
/// is reported, or if ships 3, 4 and 5, out of sight, are told anything, or if a view or the
/// spectator's record of the round is wrong afterwards.
fn kill_is_told_to_the_killer<C: Chart>() {
    let params = small_sea();
    let (_, mut chart) = generate_with::<C>(&params);
    let [killer, victim, partner] = [ShipId(0), ShipId(1), ShipId(2)];

    chart.learn(victim, &[universal_true_clue(params.archipelago_radius)]);
    play_round(&mut chart, &[(victim, Action::ProposeAlliance { to: partner })]);
    play_round(&mut chart, &[(partner, Action::AcceptAlliance { proposer: victim })]);
    approach(&mut chart, killer, victim);

    let shot = [(killer, Action::Bombard { target: victim })];
    for _ in 1..params.hull_strength.div_ceil(params.bombard_damage) {
        play_round(&mut chart, &shot);
    }
    let clues = owned_clues(&chart, victim);
    let reports = play_round(&mut chart, &shot);

    let sunk = Event::Sunk {
        ship: victim,
        by: Some(killer),
    };
    assert!(
        told(&reports, |event| *event == sunk).contains(&killer),
        "{sunk:?} must be told to the killer"
    );
    let inherited = Event::Inherited { from: victim, clues };
    assert_eq!(
        told(&reports, |event| *event == inherited),
        BTreeSet::from([killer]),
        "{inherited:?} must be told to the killer"
    );
    assert_eq!(
        told(&reports, |event| matches!(event, Event::Inherited { .. })),
        BTreeSet::from([killer]),
        "only the killer inherits"
    );
    assert!(
        !reports
            .iter()
            .any(|report| matches!(report.event, Event::AllianceBroken { .. })),
        "an alliance ended by a sinking must not be announced"
    );
    assert_only_told(&reports, &[killer, victim, partner], "the others cannot see the victim");
    assert_spectator_has(&chart, &reports);
    assert_views_consistent(&chart);
}

/// **Main 2.2** and **Main 5.6**: a rock damages the Ship that enters it, and a Ship it sinks is
/// sunk by nobody, so its Clues go down with it.
///
/// Ship 0, holding a clue, enters a rock, leaves it and enters it again, which sinks it. Whether
/// ships in sight of the rock are told is not checked: the spec does not say. Panics if ship 0 is
/// not told of the rock it survives, if a ship that cannot see the rock is told anything, or if
/// the sinking is given a killer or an heir.
fn rock_is_told_to_the_ship_and_has_no_killer<C: Chart>() {
    let (mut chart, rocks) = sea_with_open_rock::<C>(&small_sea());
    let ship = ShipId(0);
    let radius = chart.params().archipelago_radius;
    chart.learn(ship, &[universal_true_clue(radius)]);

    let clear = clear_water(&chart);
    let beside = sail(&mut chart, ship, |cell| {
        clear.contains(&cell) && rocks.iter().any(|rock| rock.distance(cell) == 1)
    });
    let rock = *rocks
        .iter()
        .find(|rock| rock.distance(beside) == 1)
        .expect("the ship was sailed next to a rock");

    let struck = step(&mut chart, ship, rock);
    assert!(
        told(&struck, |event| *event == Event::StruckRock { ship }).contains(&ship),
        "{ship:?} must be told it struck a rock"
    );
    step(&mut chart, ship, beside);
    let sunk = step(&mut chart, ship, rock);
    assert!(chart.is_sunken(ship), "entering a rock twice must sink {ship:?}");

    for id in told(&struck, |_| true).union(&told(&sunk, |_| true)) {
        assert!(
            *id == ship || sees(&chart, *id, rock),
            "{id:?} cannot see the rock and must be told nothing"
        );
    }
    for report in &sunk {
        assert!(
            !matches!(report.event, Event::Sunk { by: Some(_), .. } | Event::Inherited { .. }),
            "a ship sunk on a rock has no killer and no heir, got {report:?}"
        );
    }
}

/// **Main 5.3** and **Main 5.5**: mooring and asking for a Clue concern the Ship that does it, and
/// `AskClue` always gets an answer, even if it is a refusal or a wait.
///
/// Ship 0 sails next to an Island, tries to moor every round until it is accepted, since an Island
/// may not turn a Ship away forever (**Main 4.1**), then asks for the clue. What the Island answers
/// is not checked. Panics if the Island refuses for half of the round cap, if ship 0 is not told it
/// moored, if it does not get exactly one answer, or if any other ship is told anything.
fn island_events_are_private<C: Chart>() {
    let (_, mut chart) = generate_with::<C>(&small_sea());
    let ship = ShipId(0);
    let anchorages: Vec<Cell> = chart
        .map()
        .clear_cells()
        .filter(|&cell| adjacent_island(&chart, cell).is_some())
        .collect();
    let anchorage = sail(&mut chart, ship, |cell| anchorages.contains(&cell));
    let island = adjacent_island(&chart, anchorage).expect("the ship was sailed next to an Island");

    let reports = moor(&mut chart, ship, island);
    assert!(
        told(&reports, |event| *event == Event::Moored { island }).contains(&ship),
        "{ship:?} must be told it moored at {island:?}"
    );
    assert_only_told(&reports, &[ship], "mooring is private");

    let reports = play_round(&mut chart, &[(ship, Action::AskClue)]);
    let answers = reports
        .iter()
        .filter(|report| {
            matches!(report.event, Event::Answered { island: from, .. } if from == island) && report.to.contains(&ship)
        })
        .count();
    assert_eq!(answers, 1, "AskClue must get exactly one answer from {island:?}");
    assert_only_told(&reports, &[ship], "the answer of an Island is private");
}

/// **Main 4.1**: an Island never lies; **Protocol 8.2**: the Chart drops the history entries it has
/// no record of, and reports [`Event::Visitors`] only to the moored Ship.
///
/// Three ships moor at each Island, twice, one after the other. An Island need not disclose anything,
/// so silence passes. Panics if another ship is told anything, if a ship is told of its own visits,
/// or if a visit told never happened.
fn visits_told_are_true_and_private<C: Chart>() {
    let (_, mut chart) = generate_with::<C>(&small_sea());
    for island in (0..chart.params().island_count).map(IslandId) {
        let mut happened: BTreeMap<ShipId, BTreeSet<Round>> = BTreeMap::new();
        for ship in ALL_SHIPS[..3].repeat(2) {
            let home = position(&chart, ship);
            sail_to_island(&mut chart, ship, island);
            let reports = moor(&mut chart, ship, island);
            assert_only_told(&reports, &[ship], "what an Island tells is private");

            for Report { event, .. } in &reports {
                let Event::Visitors { visits, .. } = event else {
                    continue;
                };
                assert!(
                    !visits.contains_key(&ship),
                    "{event:?} tells {ship:?} of its own visits"
                );
                for (visitor, rounds) in visits {
                    assert!(
                        rounds
                            .iter()
                            .all(|round| happened.get(visitor).is_some_and(|known| known.contains(round))),
                        "{event:?} tells of a visit of {visitor:?} that never happened, only {happened:?} did"
                    );
                }
            }
            // `moor` closed the round in which the ship moored.
            happened.entry(ship).or_default().insert(chart.round() - 1);
            sail(&mut chart, ship, |cell| cell == home);
        }
    }
}

/// **Main 10.5** Application: no two Ships share a cell, none is on land or outside the sea, hulls
/// stay within hull strength, and no Ship moves more than one cell in a round. **Main 10.1**: the
/// same seed and the same actions give the same game.
///
/// Plays up to [`GAME_ROUNDS`] rounds of random legal actions, chosen by a generator seeded with
/// the seed of the world, and replays them on a second chart from the same seed. Only the first
/// chart is asked about the actions not chosen, so a `validate` that changes the state shows up
/// too. Panics if one of those rules is broken, if a report reaches a ship it cannot concern, or
/// if the two charts differ after any round.
fn random_game_is_valid_and_replayable<C: Chart>() {
    let params = small_sea();
    let (seed, mut chart) = generate_with::<C>(&params);
    let mut replay = generate_reported::<C>(seed, &params).expect("same seed must succeed deterministically");
    let mut rng = StdRng::seed_from_u64(seed);

    for round in 1..=GAME_ROUNDS {
        let before = actual_positions(&chart);
        let mut actions = Vec::new();
        for ship in ALL_SHIPS {
            // Checked at its turn: a ship sunk earlier in the round no longer acts.
            if !chart.is_sunken(ship)
                && let Some(action) = random_legal_action(&chart, ship, &mut rng)
            {
                act(&mut chart, ship, action);
                actions.push((ship, action));
            }
        }
        let reports = chart.advance_round();

        // Water, map bounds and hulls of the ships afloat are checked by the views.
        assert_views_consistent(&chart);
        assert_spectator_has(&chart, &reports);
        let mut taken = BTreeSet::new();
        for (ship, cell) in actual_positions(&chart) {
            let Some(cell) = cell else { continue };
            assert!(taken.insert(cell), "round {round}: two ships on {cell:?}");
            assert!(
                before[&ship].is_some_and(|from| from.distance(cell) <= 1),
                "round {round}: {ship:?} went from {:?} to {cell:?}",
                before[&ship]
            );
        }
        assert_recipients_are_concerned(&chart, &actions, &reports);

        for &(ship, action) in &actions {
            act(&mut replay, ship, action);
        }
        assert_eq!(
            reports,
            replay.advance_round(),
            "round {round}: reports differ on replay of {actions:?}"
        );
        Observed::capture(&chart).assert_same(&Observed::capture(&replay), &format!("replay, round {round}"));

        if chart.outcome().is_some() {
            break;
        }
    }
}

/// Picks one of the actions `ship` may legally play now, or `None` if every one is rejected, which
/// may only happen once a right `Declare` was applied earlier in the round.
///
/// # Panics
///
/// Panics if `ship` is sunk.
fn random_legal_action<C: Chart>(chart: &C, ship: ShipId, rng: &mut StdRng) -> Option<Action> {
    let mut actions = vec![Action::Hold, Action::Declare, Action::BreakAlliance, Action::AskClue];
    actions.extend(position(chart, ship).neighbours().map(|to| Action::Move { to }));
    actions.extend((0..chart.params().island_count).map(|id| Action::Moor { island: IslandId(id) }));
    for other in ALL_SHIPS.into_iter().filter(|&other| other != ship) {
        actions.extend([
            Action::Bombard { target: other },
            Action::ProposeAlliance { to: other },
            Action::AcceptAlliance { proposer: other },
        ]);
    }
    actions.retain(|action| chart.validate(ship, action).is_ok());
    (!actions.is_empty()).then(|| actions[rng.random_range(0..actions.len())])
}

/// **Main 5.5**: public events reach everybody, private ones only the Ship they concern.
///
/// Uses only what still holds at the end of a round where ships moved and sank: who played what,
/// who is afloat, and who is moored. `Fired`, `StruckRock` and `Sunk` depend on what was in sight
/// when they happened, so they are left to the scenarios where nothing else moves.
///
/// # Panics
///
/// Panics if a public event misses a ship still afloat, if an alliance is reported broken by a ship
/// that did not break it, or if a private event reaches a ship it cannot concern.
fn assert_recipients_are_concerned<C: Chart>(chart: &C, actions: &[(ShipId, Action)], reports: &[Report]) {
    for Report { to, event } in reports {
        if let Event::AllianceBroken { by, .. } = event {
            assert!(
                actions.contains(&(*by, Action::BreakAlliance)),
                "{event:?} without a BreakAlliance"
            );
        }
        match event {
            Event::Declared { .. }
            | Event::AllianceFormed { .. }
            | Event::AllianceBroken { .. }
            | Event::AllianceProposed { .. } => {
                let told = told(reports, |other| other == event);
                for id in ALL_SHIPS {
                    assert!(
                        chart.is_sunken(id) || told.contains(&id),
                        "{event:?} was not announced to {id:?}"
                    );
                }
            }
            Event::Hit { target, .. } | Event::Missed { target } | Event::Inherited { from: target, .. } => {
                for &id in to {
                    assert!(
                        actions.contains(&(id, Action::Bombard { target: *target })),
                        "{event:?} told to {id:?}, which did not fire on {target:?}"
                    );
                }
            }
            Event::Moored { .. } | Event::Repaired { .. } | Event::Visitors { .. } | Event::Answered { .. } => {
                for &id in to {
                    assert!(
                        chart.is_sunken(id) || is_moored(chart, id),
                        "{event:?} told to {id:?}, which is not moored"
                    );
                }
            }
            Event::Fired { .. } | Event::StruckRock { .. } | Event::Sunk { .. } => {}
        }
    }
}

/// **Protocol 10.1**: the Cartographer receives the complete state, whose
/// [`events`](views::SpectatorView::events) record the reports of the round.
///
/// Reports of earlier rounds may be there too: the spec does not say. Panics if one of `reports`,
/// just returned by `advance_round`, is missing.
fn assert_spectator_has<C: Chart>(chart: &C, reports: &[Report]) {
    let events = chart.spectator_view().events;
    for report in reports {
        assert!(events.contains(report), "{report:?} is missing from the spectator view");
    }
}

/// Ships told of an event accepted by `wanted`, over all the reports of a round.
fn told(reports: &[Report], wanted: impl Fn(&Event) -> bool) -> BTreeSet<ShipId> {
    reports
        .iter()
        .filter(|report| wanted(&report.event))
        .flat_map(|report| report.to.iter().copied())
        .collect()
}

/// **Main 5.5**: whoever an event does not concern learns nothing at all.
///
/// # Panics
///
/// Panics if a ship outside `allowed` is told anything, giving `why` it must not be.
fn assert_only_told(reports: &[Report], allowed: &[ShipId], why: &str) {
    for report in reports {
        assert!(
            report.to.iter().all(|id| allowed.contains(id)),
            "{why}: only {allowed:?} may be told anything, got {report:?}"
        );
    }
}

/// **Main 5.7**: whether `cell` is in sight of the afloat `viewer` or of its ally.
///
/// # Panics
///
/// Panics if `viewer` is sunk.
fn sees<C: Chart>(chart: &C, viewer: ShipId, cell: Cell) -> bool {
    std::iter::once(viewer)
        .chain(ally(chart, viewer))
        .any(|id| visible(chart.map(), position(chart, id), cell, chart.params().vision_range))
}

/// Moves `ship` to the neighbouring cell `to` and returns the reports of that round. Everyone holds
/// until the wind allows it, which takes at most sixty rounds (**Main 2.4**).
///
/// # Panics
///
/// Panics if `ship` is sunk or the move is rejected.
fn step<C: Chart>(chart: &mut C, ship: ShipId, to: Cell) -> Vec<Report> {
    wait_for_wind(chart, ship, to);
    play_round(chart, &[(ship, Action::Move { to })])
}
