use super::{ALL_SHIPS, ChartSnapshot, assert_reports_no_leak, assert_views_consistent, generate_with};
use crate::Chart;
use geometry::Map;
use messages::messages::info_types::Action;
use shared::{Params, ShipId};
use views::{Event, Rejection};

/// Verifies [`Chart::validate`] purity/rejections and [`Chart::apply`] for unit [`Action`]s.
///
/// # Panics
///
/// Panics if `validate` mutates state, accepts illegal actions, panics on unknown ships,
/// or if `Hold` / wrong `Declare` behave incorrectly.
pub fn validate_and_unit_actions<C: Chart>() {
    let params = Params::default().with_round_cap(10);
    let (_seed, mut chart) = generate_with::<C>(&params, 10_000);

    // Invalid ship id must be rejected without panicking or mutating state.
    let snap = ChartSnapshot::capture(&chart);
    assert!(chart.validate(ShipId(99), &Action::Hold).is_err());
    snap.assert_unchanged(&chart);

    // Rejections for preconditions not met on round 1.
    for id in ALL_SHIPS {
        let snap_ship = ChartSnapshot::capture(&chart);
        assert_eq!(
            chart
                .validate(id, &Action::AskClue)
                .expect_err("not moored must reject"),
            Rejection::NotMoored
        );
        assert_eq!(
            chart
                .validate(id, &Action::BreakAlliance)
                .expect_err("not allied must reject"),
            Rejection::NotAllied
        );
        // Unapplied Ok validation must also leave state untouched.
        assert!(chart.validate(id, &Action::Hold).is_ok());
        assert!(chart.validate(id, &Action::Declare).is_ok());
        snap_ship.assert_unchanged(&chart);
    }

    // Apply Hold for ships 1..6 and wrong Declare on corner 0 for ship 0.
    let corner_0 = chart.map().corners()[0];
    let declare_action = chart.validate(ShipId(0), &Action::Declare).expect("Declare is valid");
    chart.apply(declare_action);
    assert_eq!(chart.outcome(), None, "declaring on a corner must not win the game");

    for &id in &ALL_SHIPS[1..] {
        let hold = chart.validate(id, &Action::Hold).expect("Hold is valid");
        chart.apply(hold);
    }

    let reports = chart.advance_round();
    assert_reports_no_leak(&chart, &reports);
    assert_views_consistent(&chart);
    assert_eq!(chart.outcome(), None);

    let declared_broadcast = reports.iter().any(|r| {
        matches!(
            r.event,
            Event::Declared { ship, cell } if ship == ShipId(0) && cell == corner_0
        ) && ALL_SHIPS.iter().all(|id| r.to.contains(id))
    });
    assert!(
        declared_broadcast,
        "wrong Declare must broadcast Event::Declared to all 6 ships"
    );
}
