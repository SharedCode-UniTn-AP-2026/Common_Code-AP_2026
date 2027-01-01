//! The suite run against the reference Admiralty, which must pass, and against broken ones, each of
//! which its targeted check must fail.

mod reference;

use super::conformance::{StubChart, stub_map};
use super::{
    Admiralty, GameRecord, all, chart_use, default_params, game_over, rejections, views, welcome, welcome_map,
};
use crate::{Chart, GenError};
use geometry::{DefaultMap, Map};
use messages::harness_prelude::{AdmiraltyChannelManager, Outcome};
use reference::{Fault, Reference, play_with};
use shared::{Params, Seed, TurnMode};
use std::panic::catch_unwind;

/// The smallest `Params` the suite accepts, to keep the failing runs short.
fn quick() -> Params {
    default_params().with_round_cap(3).with_round_deadline_ms(50)
}

macro_rules! broken {
    ($name:ident) => {
        struct $name;
        impl Admiralty for $name {
            fn play<C: Chart>(
                seed: Seed,
                params: Params,
                mode: TurnMode,
                channels: AdmiraltyChannelManager<DefaultMap>,
            ) -> Result<(Outcome, GameRecord), GenError> {
                play_with::<C>(Some(Fault::$name), seed, params, mode, channels)
            }
        }
    };
}

broken!(NoWelcome);
broken!(DoubleGameOver);
broken!(BatchValidate);
broken!(PanicOnBadToken);
broken!(NeverReturn);
broken!(StaleView);

#[test]
fn reference_conforms() {
    all::<Reference>();
}

#[test]
fn missing_welcome_fails_welcome() {
    assert!(catch_unwind(|| welcome::<NoWelcome>(quick())).is_err());
}

#[test]
fn second_game_over_fails_game_over() {
    assert!(catch_unwind(|| game_over::<DoubleGameOver>(quick())).is_err());
}

#[test]
fn stale_validate_fails_chart_use() {
    assert!(catch_unwind(|| chart_use::<BatchValidate>(quick())).is_err());
}

#[test]
fn panic_on_bad_input_fails_rejections() {
    assert!(catch_unwind(|| rejections::<PanicOnBadToken>(quick())).is_err());
}

#[test]
#[should_panic(expected = "the Chart's view for this Ship in round 2")]
fn stale_view_fails_views() {
    views::<StaleView>(quick());
}

#[test]
fn hanging_admiralty_fails_instead_of_freezing() {
    assert!(catch_unwind(|| welcome::<NeverReturn>(quick())).is_err());
}

#[test]
#[should_panic(expected = "round_cap must be at least 3")]
fn params_below_minimum_are_refused() {
    welcome::<Reference>(default_params().with_round_cap(2));
}

#[test]
fn welcome_map_copies_any_map() {
    let map = stub_map(4).unwrap();
    assert_eq!(welcome_map(&map), map);
    let chart = StubChart::generate(7, &default_params()).unwrap();
    assert_eq!(welcome_map(chart.map()).radius(), default_params().archipelago_radius);
}
