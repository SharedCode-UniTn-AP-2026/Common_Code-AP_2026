use super::helpers::{generate_with, hold_all};
use crate::Chart;
use messages::messages::info_types::Action;
use shared::{Params, ShipId};

/// Verifies [`Chart::apply`] for unit [`Action`]s on a fresh chart.
///
/// # Panics
///
/// Panics if applying `Hold` or a wrong `Declare` ends the game or advances the round.
pub fn apply<C: Chart>() {
    holding_does_not_advance_the_round::<C>();
    wrong_declare_does_not_end_the_game::<C>();
}

/// Panics if applying `Hold` for everyone changes the round or ends the game.
fn holding_does_not_advance_the_round<C: Chart>() {
    let (_, mut chart) = generate_with::<C>(&Params::default(), 10_000);
    hold_all(&mut chart);
    assert_eq!(chart.round(), 1, "only advance_round may advance the round");
    assert_eq!(chart.outcome(), None);
}

/// Panics if declaring a corner, which is never the treasure, ends the game.
fn wrong_declare_does_not_end_the_game<C: Chart>() {
    let (_, mut chart) = generate_with::<C>(&Params::default(), 10_000);
    let declare = chart.validate(ShipId(0), &Action::Declare).expect("Declare is valid");
    chart.apply(declare);
    assert_eq!(chart.outcome(), None, "declaring on a corner must not win the game");
}
