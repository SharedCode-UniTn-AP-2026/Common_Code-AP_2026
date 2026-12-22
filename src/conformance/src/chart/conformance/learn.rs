use super::helpers::{
    ALL_SHIPS, generate_reported, generate_with, hold_round, owned_clues, play_round, universal_true_clue,
};
use crate::Chart;
use messages::messages::info_types::Action;
use shared::{Params, Round, ShipId};
use std::collections::BTreeSet;

/// Ship used as the learner in the scenarios below.
const LEARNER: ShipId = ShipId(2);

/// Checks [`Chart::learn`] against **Main 3.2** and **Main 10.5** (Clues, Ranking).
///
/// Passing guarantees that learned clues, one or several at a time, are added to the ship's clues and
/// kept when more are learned, that no other ship gets them, not even an ally, and that learning clues the Chart never issued leaves the final ranking exactly as it
/// would have been without them.
///
/// Learning for a ship outside the roster is unspecified and not tested.
///
/// # Panics
///
/// Panics if a learned clue is missing or a held clue is dropped, if learning changes the final
/// outcome, if `Hold` is rejected, or if generation fails for 100 random seeds.
pub fn learn<C: Chart>() {
    records_and_keeps_clues::<C>();
    records_every_clue_for_the_receiver_alone::<C>();
    learned_clues_do_not_change_ranking::<C>();
}

/// Plays `rounds` rounds where every ship holds.
///
/// # Panics
///
/// Panics if `Hold` is rejected for any ship.
fn hold_rounds<C: Chart>(chart: &mut C, rounds: Round) {
    for _ in 0..rounds {
        hold_round(chart);
    }
}

/// **Main 3.2**: once a Ship has a Clue it has it for the rest of the game; **Main 10.5**: a
/// Ship's Clue set never shrinks.
///
/// Panics unless the learner holds the first clue after learning it, and both clues after
/// learning a second one.
fn records_and_keeps_clues<C: Chart>() {
    let params = Params::default();
    let (_, mut chart) = generate_with::<C>(&params);
    let first = universal_true_clue(params.archipelago_radius);
    let second = universal_true_clue(params.archipelago_radius.saturating_add(5));

    chart.learn(LEARNER, &[first]);
    assert!(owned_clues(&chart, LEARNER).contains(&first), "first clue not recorded");

    chart.learn(LEARNER, &[second]);
    let held = owned_clues(&chart, LEARNER);
    assert!(held.contains(&first), "first clue dropped after learning a second");
    assert!(held.contains(&second), "second clue not recorded");
}

/// **Main 6.5**: a message may carry several Clues; **Main 5.7**: an alliance does not pool Clues.
///
/// The learner allies with another ship, then learns two clues at once. Panics unless it holds both
/// and nobody else holds any.
fn records_every_clue_for_the_receiver_alone<C: Chart>() {
    let friend = ShipId(3);
    let params = Params::default();
    let (_, mut chart) = generate_with::<C>(&params);
    play_round(&mut chart, &[(LEARNER, Action::ProposeAlliance { to: friend })]);
    play_round(&mut chart, &[(friend, Action::AcceptAlliance { proposer: LEARNER })]);

    let sent = [0, 5].map(|extra| universal_true_clue(params.archipelago_radius.saturating_add(extra)));
    chart.learn(LEARNER, &sent);
    for id in ALL_SHIPS {
        let expected = if id == LEARNER {
            BTreeSet::from(sent)
        } else {
            BTreeSet::new()
        };
        assert_eq!(
            owned_clues(&chart, id),
            expected,
            "{sent:?} were sent to {LEARNER:?} alone, wrong for {id:?}"
        );
    }
}

/// **Main 10.5** Ranking: a Ship sent nothing but true Clues it was never issued ranks exactly
/// where it would have without them.
///
/// Two charts from one seed play the same hold rounds up to the cap; only one has the learner
/// sent a clue. Panics unless both end with the same outcome.
fn learned_clues_do_not_change_ranking<C: Chart>() {
    let cap = 3;
    let params = Params::default().with_round_cap(cap);
    let (seed, mut taught) = generate_with::<C>(&params);
    let mut untaught = generate_reported::<C>(seed, &params).expect("same seed must succeed deterministically");

    taught.learn(LEARNER, &[universal_true_clue(params.archipelago_radius)]);
    hold_rounds(&mut taught, cap);
    hold_rounds(&mut untaught, cap);

    assert!(untaught.outcome().is_some(), "game must end at the round cap");
    assert_eq!(
        taught.outcome(),
        untaught.outcome(),
        "learning an unissued clue changed the outcome"
    );
}
