use super::helpers::{ALL_SHIPS, Observed, generate_with};
use crate::Chart;
use messages::messages::info_types::Action;
use shared::{Params, ShipId};
use views::Rejection;

/// Verifies [`Chart::validate`] on a fresh chart: rejections, acceptances, and that it never mutates state.
///
/// # Panics
///
/// Panics if `validate` mutates state, accepts illegal actions, rejects legal ones,
/// or panics on unknown ships.
pub fn validate<C: Chart>() {
    let (_, chart) = generate_with::<C>(&Params::default());

    rejects_unknown_ship(&chart);
    rejects_ask_clue_when_not_moored(&chart);
    rejects_break_alliance_when_not_allied(&chart);
    accepts_hold(&chart);
    accepts_declare(&chart);
}

/// Runs `check` and panics if it changed anything observable on `chart`.
fn assert_pure<C: Chart>(chart: &C, check: impl FnOnce(&C)) {
    let before = Observed::capture(chart);
    check(chart);
    before.assert_same(&Observed::capture(chart), "validate");
}

/// Panics unless an action for a [`ShipId`] outside the roster is rejected.
fn rejects_unknown_ship<C: Chart>(chart: &C) {
    assert_pure(chart, |chart| {
        assert!(chart.validate(ShipId(99), &Action::Hold).is_err());
    });
}

/// Panics unless `AskClue` is rejected with [`Rejection::NotMoored`] for every ship.
fn rejects_ask_clue_when_not_moored<C: Chart>(chart: &C) {
    assert_pure(chart, |chart| {
        for id in ALL_SHIPS {
            let err = chart
                .validate(id, &Action::AskClue)
                .expect_err("not moored must reject");
            assert_eq!(err, Rejection::NotMoored);
        }
    });
}

/// Panics unless `BreakAlliance` is rejected with [`Rejection::NotAllied`] for every ship.
fn rejects_break_alliance_when_not_allied<C: Chart>(chart: &C) {
    assert_pure(chart, |chart| {
        for id in ALL_SHIPS {
            let err = chart
                .validate(id, &Action::BreakAlliance)
                .expect_err("not allied must reject");
            assert_eq!(err, Rejection::NotAllied);
        }
    });
}

/// Panics unless `Hold` is accepted for every ship.
fn accepts_hold<C: Chart>(chart: &C) {
    assert_pure(chart, |chart| {
        for id in ALL_SHIPS {
            assert!(chart.validate(id, &Action::Hold).is_ok());
        }
    });
}

/// Panics unless `Declare` is accepted for every ship.
fn accepts_declare<C: Chart>(chart: &C) {
    assert_pure(chart, |chart| {
        for id in ALL_SHIPS {
            assert!(chart.validate(id, &Action::Declare).is_ok());
        }
    });
}
