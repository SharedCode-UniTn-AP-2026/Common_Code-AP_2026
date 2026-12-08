//! Integration tests for [`ShipStatus`], [`ShipView`] and [`SpectatorView`].
//!
//! Verifies field-by-field structural equality, cloning, and `Debug` formatting
//! using only the public types provided by the workspace.
mod common;

use crate::common::{ArraySource, MapSource, assert_clone, assert_debug, assert_eq_trait};
use ap_2026_common_code_views::{Event, Report, ShipInfo, ShipStatus, ShipView, SpectatorView};
use clues::Clue;
use geometry::Cell;
use shared::ShipId;
use std::collections::BTreeSet;

// Helper functions
fn empty_positions() -> [Option<Cell>; 6] {
    std::array::from_fn(|_| None)
}

fn empty_views() -> [Option<ShipView>; 6] {
    std::array::from_fn(|_| None)
}

fn spectator(
    ship_position: [Option<Cell>; 6],
    ship_views: [Option<ShipView>; 6],
    events: Vec<Report>,
) -> SpectatorView {
    SpectatorView {
        ship_position: Box::new(ArraySource::new(ship_position)),
        ship_views: Box::new(ArraySource::new(ship_views)),
        events,
    }
}

fn report(to: ShipId, event: Event) -> Report {
    Report {
        to: BTreeSet::from([to]),
        event,
    }
}

#[test]
fn ship_status_afloat_compares_every_field() {
    // `Cell` uses axial coordinates `(q, r)` with public `i32` fields.
    let base = ShipStatus::Afloat {
        position: Cell { q: 2, r: -1 },
        hull: 3,
        moored: false,
        ally: Some(ShipId(1)),
        owned_clues: BTreeSet::new(),
    };

    // Identical clone must compare equal.
    assert_eq!(base, base.clone());
    assert!(!format!("{base:?}").is_empty());

    // Changing any single field (`position`, `hull`, `moored`, `ally`) must break equality.
    let diff_position = ShipStatus::Afloat {
        position: Cell { q: 2, r: 0 },
        hull: 3,
        moored: false,
        ally: Some(ShipId(1)),
        owned_clues: BTreeSet::new(),
    };
    let diff_hull = ShipStatus::Afloat {
        position: Cell { q: 2, r: -1 },
        hull: 2,
        moored: false,
        ally: Some(ShipId(1)),
        owned_clues: BTreeSet::new(),
    };
    let diff_moored = ShipStatus::Afloat {
        position: Cell { q: 2, r: -1 },
        hull: 3,
        moored: true,
        ally: Some(ShipId(1)),
        owned_clues: BTreeSet::new(),
    };
    let diff_ally = ShipStatus::Afloat {
        position: Cell { q: 2, r: -1 },
        hull: 3,
        moored: false,
        ally: None,
        owned_clues: BTreeSet::new(),
    };
    let diff_ally_id = ShipStatus::Afloat {
        position: Cell { q: 2, r: -1 },
        hull: 3,
        moored: false,
        ally: Some(ShipId(2)),
        owned_clues: BTreeSet::new(),
    };
    let diff_clue = ShipStatus::Afloat {
        position: Cell { q: 2, r: -1 },
        hull: 3,
        moored: false,
        ally: Some(ShipId(1)),
        owned_clues: BTreeSet::from([Clue::Beyond {
            centre: Cell { q: 0, r: 0 },
            radius: 5,
        }]),
    };
    let extra_clue = ShipStatus::Afloat {
        position: Cell { q: 2, r: -1 },
        hull: 3,
        moored: false,
        ally: Some(ShipId(1)),
        owned_clues: BTreeSet::from([
            Clue::Beyond {
                centre: Cell { q: 0, r: 0 },
                radius: 5,
            },
            Clue::Beyond {
                centre: Cell { q: 0, r: 0 },
                radius: 4,
            },
        ]),
    };

    assert_ne!(base, diff_position);
    assert_ne!(base, diff_hull);
    assert_ne!(base, diff_moored);
    assert_ne!(base, diff_ally);
    assert_ne!(base, diff_ally_id);
    assert_ne!(base, diff_clue);
    assert_ne!(diff_clue, extra_clue);
}

#[test]
fn ship_status_sunk_compares_round_and_clues_and_differs_from_afloat() {
    // `shared::Round` is a type alias for `u32`.
    let sunk = ShipStatus::Sunk {
        sunk_round: 5,
        full_strength_clues_at_sinking: 2,
    };
    let diff_round = ShipStatus::Sunk {
        sunk_round: 6,
        full_strength_clues_at_sinking: 2,
    };
    let diff_clues = ShipStatus::Sunk {
        sunk_round: 5,
        full_strength_clues_at_sinking: 3,
    };
    let afloat = ShipStatus::Afloat {
        position: Cell { q: 0, r: 0 },
        hull: 100,
        moored: false,
        ally: None,
        owned_clues: BTreeSet::new(),
    };

    assert_eq!(sunk, sunk.clone());
    assert_ne!(sunk, diff_round);
    assert_ne!(sunk, diff_clues);
    assert_ne!(sunk, afloat);
    assert_debug::<ShipStatus>();
}

#[test]
fn ship_view_compares_visible_entries_and_status() {
    let status = ShipStatus::Afloat {
        position: Cell { q: 0, r: 0 },
        hull: 5,
        moored: false,
        ally: None,
        owned_clues: BTreeSet::new(),
    };

    let view_a = ShipView {
        ship_position: Box::new(ArraySource::new([Some(Cell { q: 1, r: 0 }), Some(Cell { q: 0, r: 1 })])),
        ship_status: status.clone(),
    };

    // The only difference in content is the order
    let view_reordered = ShipView {
        ship_position: Box::new(ArraySource::new([Some(Cell { q: 0, r: 1 }), Some(Cell { q: 1, r: 0 })])),
        ship_status: status,
    };

    let view_sunk = ShipView {
        ship_position: Box::new(ArraySource::new([])),
        ship_status: ShipStatus::Sunk {
            sunk_round: 4,
            full_strength_clues_at_sinking: 0,
        },
    };

    assert_ne!(view_a, view_reordered);
    assert_ne!(view_a, view_sunk);
    assert_debug::<ShipView>();
}

#[test]
fn spectator_view_compares_every_field() {
    let cell_a = Cell { q: 0, r: 0 };
    let cell_b = Cell { q: 1, r: 0 };
    let first_view = ShipView {
        ship_position: Box::new(ArraySource::new([Some(cell_b)])),
        ship_status: ShipStatus::Afloat {
            position: cell_a,
            hull: 10,
            moored: false,
            ally: None,
            owned_clues: BTreeSet::new(),
        },
    };
    let same_first_view = ShipView {
        ship_position: Box::new(ArraySource::new([Some(cell_b)])),
        ship_status: ShipStatus::Afloat {
            position: cell_a,
            hull: 10,
            moored: false,
            ally: None,
            owned_clues: BTreeSet::new(),
        },
    };
    let second_view = ShipView {
        ship_position: Box::new(ArraySource::new([])),
        ship_status: ShipStatus::Sunk {
            sunk_round: 2,
            full_strength_clues_at_sinking: 0,
        },
    };

    let positions_a = empty_positions();
    let mut positions_b = positions_a;
    positions_b[0] = Some(cell_a);

    let mut views_with_first = empty_views();
    views_with_first[0] = Some(first_view);
    let mut same_views_with_first = empty_views();
    same_views_with_first[0] = Some(same_first_view);
    let mut views_with_second = empty_views();
    views_with_second[0] = Some(second_view);

    let base = spectator(positions_a, views_with_first, vec![]);
    let same = spectator(positions_a, same_views_with_first, vec![]);
    let diff_position = spectator(positions_b, empty_views(), vec![]);
    let diff_views = spectator(positions_a, views_with_second, vec![]);

    assert_eq!(base, same);
    assert_ne!(base, diff_position);
    assert_ne!(base, diff_views);
}

#[test]
fn spectator_view_compares_events_and_event_order() {
    let base = spectator(
        empty_positions(),
        empty_views(),
        vec![
            report(
                ShipId(0),
                Event::Hit {
                    target: ShipId(1),
                    hull_left: 0,
                },
            ),
            report(
                ShipId(1),
                Event::Sunk {
                    ship: ShipId(1),
                    by: Some(ShipId(0)),
                },
            ),
        ],
    );
    let same = spectator(
        empty_positions(),
        empty_views(),
        vec![
            report(
                ShipId(0),
                Event::Hit {
                    target: ShipId(1),
                    hull_left: 0,
                },
            ),
            report(
                ShipId(1),
                Event::Sunk {
                    ship: ShipId(1),
                    by: Some(ShipId(0)),
                },
            ),
        ],
    );
    let diff_order = spectator(
        empty_positions(),
        empty_views(),
        vec![
            report(
                ShipId(1),
                Event::Sunk {
                    ship: ShipId(1),
                    by: Some(ShipId(0)),
                },
            ),
            report(
                ShipId(0),
                Event::Hit {
                    target: ShipId(1),
                    hull_left: 0,
                },
            ),
        ],
    );
    let diff_event = spectator(
        empty_positions(),
        empty_views(),
        vec![
            report(
                ShipId(0),
                Event::Hit {
                    target: ShipId(1),
                    hull_left: 0,
                },
            ),
            report(
                ShipId(1),
                Event::Fired {
                    by: ShipId(0),
                    target: ShipId(1),
                },
            ),
        ],
    );
    let diff_event_content = spectator(
        empty_positions(),
        empty_views(),
        vec![
            report(
                ShipId(0),
                Event::Hit {
                    target: ShipId(2),
                    hull_left: 0,
                },
            ),
            report(
                ShipId(1),
                Event::Sunk {
                    ship: ShipId(2),
                    by: Some(ShipId(0)),
                },
            ),
        ],
    );
    let diff_event_count = spectator(
        empty_positions(),
        empty_views(),
        vec![report(
            ShipId(0),
            Event::Hit {
                target: ShipId(1),
                hull_left: 0,
            },
        )],
    );
    let diff_no_event = spectator(empty_positions(), empty_views(), vec![]);

    assert_eq!(base, same);
    assert_ne!(base, diff_order);
    assert_ne!(base, diff_event);
    assert_ne!(base, diff_event_content);
    assert_ne!(base, diff_event_count);
    assert_ne!(base, diff_no_event);
}

#[test]
fn spectator_view_equality_uses_keyed_source_contract() {
    let array_view = SpectatorView {
        ship_position: Box::new(ArraySource::new([Some(Cell { q: 0, r: 0 }), None])),
        ship_views: Box::new(ArraySource::<ShipView, 0>::new([])),
        events: vec![],
    };
    let map_view = SpectatorView {
        ship_position: Box::new(MapSource::<Cell>::new([
            (ShipId(0), Some(Cell { q: 0, r: 0 })),
            (ShipId(1), None),
        ])),
        ship_views: Box::new(MapSource::<ShipView>::new([])),
        events: vec![],
    };

    assert_eq!(array_view, map_view);
}

#[test]
fn spectator_view_empty_case_is_equal() {
    let empty_a = spectator(empty_positions(), empty_views(), vec![]);
    let empty_b = spectator(empty_positions(), empty_views(), vec![]);

    assert_eq!(empty_a, empty_b);
}

#[test]
fn view_types_implement_documented_traits() {
    assert_debug::<ShipStatus>();
    assert_clone::<ShipStatus>();
    assert_eq_trait::<ShipStatus>();

    assert_debug::<ShipView>();
    assert_eq_trait::<ShipStatus>();

    assert_debug::<SpectatorView>();
    assert_debug::<Box<ShipInfo<Cell>>>();
    assert_debug::<Box<ShipInfo<ShipView>>>();
}
