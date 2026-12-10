use super::helpers::{ALL_SHIPS, generate_with};
use crate::Chart;
use messages::messages::info_types::Action;
use shared::{Params, ShipId};
use views::Rejection;

/// Checks [`Chart::validate`] on a fresh chart against **Main 5.3**, **Main 5.7**, **Main 6.6**,
/// **Main 7.5** and **Main 10.3**.
///
/// Passing guarantees that `AskClue` is rejected with [`Rejection::NotMoored`] and `BreakAlliance`
/// with [`Rejection::NotAllied`] for every ship; that `Hold` and `Declare` are accepted for every
/// ship; and that actions naming a ship outside the roster are rejected without panicking.
///
/// Purity (**Protocol 8.2**: "validate never mutates") is guaranteed by the `&self` signature
/// unless the implementation uses interior mutability, which this suite does not test.
///
/// # Panics
///
/// Panics if `validate` accepts one of those illegal actions, rejects a legal one, returns the
/// wrong [`Rejection`], or if generation fails for 100 random seeds.
pub fn validate<C: Chart>() {
    let (_, chart) = generate_with::<C>(&Params::default());

    rejects_out_of_roster_ids_in_actions(&chart);
    rejects_ask_clue_when_not_moored(&chart);
    rejects_break_alliance_when_not_allied(&chart);
    accepts_hold(&chart);
    accepts_declare(&chart);
}

/// **Main 7.5** and **Main 10.3**: an action naming a Ship that does not exist is rejected, not
/// a reason to panic. The spec names no [`Rejection`] for it, so any rejection is accepted.
///
/// Panics unless `Bombard`, `ProposeAlliance` and `AcceptAlliance` naming `ShipId(6)` or
/// `ShipId(255)` are rejected.
fn rejects_out_of_roster_ids_in_actions<C: Chart>(chart: &C) {
    for unknown in [ShipId(6), ShipId(255)] {
        let actions = [
            Action::Bombard { target: unknown },
            Action::ProposeAlliance { to: unknown },
            Action::AcceptAlliance { proposer: unknown },
        ];
        for action in actions {
            assert!(
                chart.validate(ShipId(0), &action).is_err(),
                "{action:?} names a ship outside the roster and must be rejected"
            );
        }
    }
}

/// **Main 5.3**: a Ship must be moored to ask an Island for a Clue.
///
/// Panics unless `AskClue` is rejected with [`Rejection::NotMoored`] for every ship.
fn rejects_ask_clue_when_not_moored<C: Chart>(chart: &C) {
    for id in ALL_SHIPS {
        let err = chart
            .validate(id, &Action::AskClue)
            .expect_err("not moored must reject");
        assert_eq!(err, Rejection::NotMoored, "{id:?} asked for a clue");
    }
}

/// **Main 5.7**: breaking ends an alliance, so it needs one.
///
/// Panics unless `BreakAlliance` is rejected with [`Rejection::NotAllied`] for every ship.
fn rejects_break_alliance_when_not_allied<C: Chart>(chart: &C) {
    for id in ALL_SHIPS {
        let err = chart
            .validate(id, &Action::BreakAlliance)
            .expect_err("not allied must reject");
        assert_eq!(err, Rejection::NotAllied, "{id:?} broke an alliance");
    }
}

/// **Main 5.3**: `Hold` does nothing and is always available.
///
/// Panics unless `Hold` is accepted for every ship.
fn accepts_hold<C: Chart>(chart: &C) {
    for id in ALL_SHIPS {
        assert!(chart.validate(id, &Action::Hold).is_ok(), "{id:?} must be able to hold");
    }
}

/// **Main 6.6**: a Ship may declare whenever it likes.
///
/// Panics unless `Declare` is accepted for every ship.
fn accepts_declare<C: Chart>(chart: &C) {
    for id in ALL_SHIPS {
        assert!(
            chart.validate(id, &Action::Declare).is_ok(),
            "{id:?} must be able to declare"
        );
    }
}
