use super::helpers::{ALL_SHIPS, generate_with, hold_all};
use crate::Chart;
use messages::messages::info_types::Action;
use shared::{Params, ShipId};

/// Checks [`Chart::apply`] for unit [`Action`]s on a fresh chart, against **Main 6.6** and
/// **Protocol 8**.
///
/// Passing guarantees that applying `Hold` for every ship leaves the round unchanged, and that a
/// wrong `Declare` does not end the game, neither when applied nor when the round closes.
///
/// # Panics
///
/// Panics if applying actions advances the round, if a wrong `Declare` ends the game, if `Hold` or
/// `Declare` is rejected, or if generation fails for 100 random seeds.
pub fn apply<C: Chart>() {
    holding_does_not_advance_the_round::<C>();
    wrong_declare_does_not_end_the_game::<C>();
}

/// **Protocol 8**: only `advance_round` advances the round number.
///
/// Panics if applying `Hold` for everyone changes the round.
fn holding_does_not_advance_the_round<C: Chart>() {
    let (_, mut chart) = generate_with::<C>(&Params::default());
    hold_all(&mut chart);
    assert_eq!(chart.round(), 1, "only advance_round may advance the round");
}

/// **Main 6.6**: a wrong declaration wastes a round and is announced, nothing more. A ship
/// declaring on its starting corner is always wrong, because the Treasure is never a corner
/// (**Main 2.3** step 7).
///
/// Ship 0 declares while the others hold. Panics if the game has an outcome after the actions are
/// applied or after the round closes (**Protocol 8.2**: the end of the game is checked there).
fn wrong_declare_does_not_end_the_game<C: Chart>() {
    let (_, mut chart) = generate_with::<C>(&Params::default());
    for id in ALL_SHIPS {
        let action = if id == ShipId(0) { Action::Declare } else { Action::Hold };
        let valid = chart.validate(id, &action).expect("Hold and Declare are valid");
        chart.apply(valid);
    }
    assert_eq!(
        chart.outcome(),
        None,
        "a wrong Declare must not end the game when applied"
    );

    chart.advance_round();
    assert_eq!(
        chart.outcome(),
        None,
        "a wrong Declare must not end the game when the round closes"
    );
}
