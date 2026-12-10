use super::helpers::{
    ALL_SHIPS, Observed, actual_positions, assert_views_consistent, generate_reported, generate_with, hold_round,
};
use crate::Chart;
use geometry::{Map, visible};
use messages::messages::info_types::Action;
use shared::{Params, ShipId};
use views::{Event, Report};

/// Rounds played by the multi-round scenarios below.
const ROUNDS: u32 = 5;

/// Checks [`Chart::advance_round`] against **Main 5.5**, **Main 6.6** and **Main 10.1**.
///
/// Passing guarantees that, over rounds where every ship holds, no report reaches a ship it must
/// not and every view stays consistent with the real state; that a wrong `Declare` is announced to
/// all six ships with the declared cell; and that two charts from the same seed fed the same
/// actions return the same reports and stay observably identical.
///
/// # Panics
///
/// Panics if a report leaks, a view becomes inconsistent, a wrong `Declare` is not broadcast,
/// replaying the same actions diverges, an action used by the scenarios is rejected, or generation
/// fails for 100 random seeds.
pub fn advance_round<C: Chart>() {
    reports_and_views_stay_consistent::<C>();
    broadcasts_wrong_declare::<C>();
    is_deterministic::<C>();
}

/// Everyone holds, except `declarer` who declares (wrongly); returns the reports of the round.
fn play_declaring_round<C: Chart>(chart: &mut C, declarer: ShipId) -> Vec<Report> {
    for id in ALL_SHIPS {
        let action = if id == declarer { Action::Declare } else { Action::Hold };
        let valid = chart.validate(id, &action).expect("action is valid");
        chart.apply(valid);
    }
    chart.advance_round()
}

/// **Main 5.5**: what a Ship is told follows the cells it can see, with three exceptions.
///
/// Plays [`ROUNDS`] rounds where everyone holds. Panics if, after any round, a report reaches a
/// ship it must not, or a view disagrees with the real state. Everyone holding means nothing moves
/// and few events fire; scenarios with movement or fire are not covered here.
fn reports_and_views_stay_consistent<C: Chart>() {
    let (_, mut chart) = generate_with::<C>(&Params::default().with_round_cap(ROUNDS));
    for _ in 0..ROUNDS {
        let reports = hold_round(&mut chart);
        assert_reports_no_leak(&chart, &reports);
        assert_views_consistent(&chart);
    }
}

/// **Main 6.6**: a declaration is announced to every Ship, with the cell that was named.
///
/// Panics unless ship 0 declaring on its corner produces an `Event::Declared` for that cell sent
/// to all six ships.
fn broadcasts_wrong_declare<C: Chart>() {
    let (_, mut chart) = generate_with::<C>(&Params::default().with_round_cap(ROUNDS));
    let corner_0 = chart.map().corners()[0];

    let reports = play_declaring_round(&mut chart, ShipId(0));

    let broadcast = reports.iter().any(|r| {
        matches!(r.event, Event::Declared { ship, cell } if ship == ShipId(0) && cell == corner_0)
            && ALL_SHIPS.iter().all(|id| r.to.contains(id))
    });
    assert!(broadcast, "wrong Declare must broadcast Event::Declared to all 6 ships");
}

/// **Main 10.1**: the same seed and the same actions give the same game.
///
/// Panics if two charts from the same seed return different reports, or differ observably, in any
/// of three rounds where a different ship declares each time.
fn is_deterministic<C: Chart>() {
    let params = Params::default().with_round_cap(6);
    let (seed, mut a) = generate_with::<C>(&params);
    let mut b = generate_reported::<C>(seed, &params).expect("same seed must succeed deterministically");

    for (round, &declarer) in (1..=3).zip(&ALL_SHIPS[1..]) {
        let reports_a = play_declaring_round(&mut a, declarer);
        let reports_b = play_declaring_round(&mut b, declarer);
        assert_eq!(reports_a, reports_b, "reports differ in round {round}");
        Observed::capture(&a).assert_same(&Observed::capture(&b), &format!("same seed, round {round}"));
    }
}

/// Checks that the recipients of `reports` respect visibility and the broadcast rules of
/// **Main 5.5**.
///
/// # Panics
///
/// Panics if a report reaches a ship outside its permitted recipients, or misses one it must reach.
fn assert_reports_no_leak<C: Chart>(chart: &C, reports: &[Report]) {
    for report in reports {
        match &report.event {
            Event::Declared { .. } | Event::AllianceFormed { .. } | Event::AllianceBroken { .. } => {
                assert_reaches_afloat_ships(chart, report);
            }
            Event::Fired { target, .. } => assert_fired_recipients(chart, report, *target),
            Event::Hit { .. }
            | Event::Missed { .. }
            | Event::Inherited { .. }
            | Event::Moored { .. }
            | Event::Repaired { .. }
            | Event::Visitors { .. }
            | Event::Answered { .. } => assert_single_recipient(report),
            // Not checked: who may be told depends on the ship's cell when the event happened,
            // and a ship that sank has already left it (**Main 5.6**).
            Event::StruckRock { .. } | Event::Sunk { .. } => {}
        }
    }
}

/// **Main 5.5**: alliances and declarations are announced to everybody.
///
/// Panics if a global event misses an afloat ship.
fn assert_reaches_afloat_ships<C: Chart>(chart: &C, report: &Report) {
    for &id in &ALL_SHIPS {
        assert!(
            chart.is_sunken(id) || report.to.contains(&id),
            "global event {:?} missing afloat ship {id:?}",
            report.event
        );
    }
}

/// **Main 5.5**: the victim is always told who fired; onlookers only if they can see its cell.
///
/// Panics unless `target` is told about being fired upon and only ships that can see it are told too.
fn assert_fired_recipients<C: Chart>(chart: &C, report: &Report, target: ShipId) {
    assert!(
        report.to.contains(&target) || chart.is_sunken(target),
        "victim {target:?} must receive Fired"
    );

    let positions = actual_positions(chart);
    let Some(target_pos) = positions[&target] else {
        return;
    };
    for &id in report.to.iter().filter(|&&id| id != target && !chart.is_sunken(id)) {
        let viewer_pos = positions[&id].expect("afloat recipient must have position");
        assert!(
            visible(chart.map(), viewer_pos, target_pos, chart.params().vision_range),
            "Fired leaked to {id:?} which cannot see {target:?}"
        );
    }
}

/// **Main 5.5**: private events go to the ship concerned only.
///
/// Allows zero recipients: the ship concerned may have sunk later in the same round, and a sunk
/// ship receives nothing (**Main 5.6**). Panics if a private event went to more than one ship.
fn assert_single_recipient(report: &Report) {
    assert!(
        report.to.len() <= 1,
        "private event {:?} sent to multiple ships: {:?}",
        report.event,
        report.to
    );
}
