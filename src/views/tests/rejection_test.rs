//! Integration tests for [`MailRefused`], [`RoundError`], and [`Rejection`].
//!
//! Verifies variant distinctness, `Copy`/`Clone`/`Eq`/`Debug` traits,
//! payload comparisons, and the documented chart-vs-admiralty split.
mod common;

use std::collections::BTreeSet;
use ap_2026_common_code_views::{MailRefused, Rejection, RoundError};
use shared::ShipId;
use crate::common::{assert_clone, assert_copy, assert_debug, assert_eq_trait};

// Thanks to these "tests", other tests will fail when we add a new variant to the enums, ensuring that we update the tests when doing that
fn rejection_name(variant: Rejection) -> &'static str {
    match variant {
        Rejection::NotANeighbour => "NotANeighbour",
        Rejection::OutsideArchipelago => "OutsideArchipelago",
        Rejection::CellIsLand => "CellIsLand",
        Rejection::CellOccupied => "CellOccupied",
        Rejection::AgainstTheWind => "AgainstTheWind",
        Rejection::NotMoored => "NotMoored",
        Rejection::OutOfRange => "OutOfRange",
        Rejection::NotVisible => "NotVisible",
        Rejection::AlreadyAllied { .. } => "AlreadyAllied",
        Rejection::NotAllied => "NotAllied",
        Rejection::TargetHasSunk => "TargetHasSunk",
        Rejection::NoBerth => "NoBerth",
        Rejection::NoSuchProposal => "NoSuchProposal",
        Rejection::IslandRefused => "IslandRefused",
        Rejection::MailRefused => "MailRefused",
        Rejection::RoundError => "RoundError",
    }
}

fn mail_refused_name(variant: MailRefused) -> &'static str {
    match variant {
        MailRefused::TooMuchCharacters => "TooMuchCharacters",
        MailRefused::TooMuchClues => "TooMuchClues",
        MailRefused::TooMuchMessages => "TooMuchMessages",
    }
}

fn round_error_name(variant: RoundError) -> &'static str {
    match variant {
        RoundError::WrongRound { .. } => "WrongRound",
        RoundError::StaleToken => "StaleToken",
    }
}

// This is needed to check if new Rejection variants that are not explicitly handled in the tests are added
#[test]
fn every_rejection_variant_is_covered_and_distinct() {
    let variants = [
        Rejection::NotANeighbour,
        Rejection::OutsideArchipelago,
        Rejection::CellIsLand,
        Rejection::CellOccupied,
        Rejection::AgainstTheWind,
        Rejection::NotMoored,
        Rejection::OutOfRange,
        Rejection::NotVisible,
        Rejection::AlreadyAllied { with: ShipId(1) },
        Rejection::NotAllied,
        Rejection::TargetHasSunk,
        Rejection::NoBerth,
        Rejection::NoSuchProposal,
        Rejection::IslandRefused,
        Rejection::MailRefused,
        Rejection::RoundError
    ];
    let names: BTreeSet<_> = variants.iter().copied().map(rejection_name).collect();

    assert_eq!(names.len(), variants.len());
}

// This is needed to check if new MailRefused variants that are not explicitly handled in the tests are added
#[test]
fn every_mail_refused_variant_is_covered_and_distinct() {
    let variants = [
        MailRefused::TooMuchCharacters,
        MailRefused::TooMuchClues,
        MailRefused::TooMuchMessages,
    ];
    let names: BTreeSet<_> = variants.iter().copied().map(mail_refused_name).collect();

    assert_eq!(names.len(), variants.len());
}

// This is needed to check if new RoundError variants that are not explicitly handled in the tests are added
#[test]
fn every_round_error_variant_is_covered_and_distinct() {
    let variants = [
        RoundError::StaleToken,
        RoundError::WrongRound { open: 1 },
    ];
    let names: BTreeSet<_> = variants.iter().copied().map(round_error_name).collect();

    assert_eq!(names.len(), variants.len());
}

#[test]
fn mail_refused_variants_are_distinct_and_copy() {
    let variants = [
        MailRefused::TooMuchCharacters,
        MailRefused::TooMuchClues,
        MailRefused::TooMuchMessages,
    ];

    for (i, &a) in variants.iter().enumerate() {
        // Copying `a` must leave the original value usable and equal to the copy.
        let copied = a;
        assert_eq!(a, copied);
        assert!(!format!("{a:?}").is_empty());

        // Every variant must be distinct from all other variants.
        for (j, &b) in variants.iter().enumerate() {
            if i != j {
                assert_ne!(a, b);
            }
        }
    }
}

#[test]
fn round_error_compares_variants_and_open_round_field() {
    let wrong_r1 = RoundError::WrongRound { open:1 };
    let wrong_r1_copy = wrong_r1; // Verifies `Copy` semantics
    let wrong_r2 = RoundError::WrongRound { open: 2 };
    let stale = RoundError::StaleToken;

    assert_eq!(wrong_r1, wrong_r1_copy);
    assert_ne!(wrong_r1, wrong_r2);
    assert_ne!(wrong_r1, stale);
    assert_eq!(stale, RoundError::StaleToken);
    assert_debug::<RoundError>();
}

#[test]
fn rejection_all_sixteen_variants_are_pairwise_distinct() {
    let all_variants = [
        Rejection::NotANeighbour,
        Rejection::OutsideArchipelago,
        Rejection::CellIsLand,
        Rejection::CellOccupied,
        Rejection::AgainstTheWind,
        Rejection::NotMoored,
        Rejection::OutOfRange,
        Rejection::NotVisible,
        Rejection::AlreadyAllied { with: ShipId(1) },
        Rejection::NotAllied,
        Rejection::TargetHasSunk,
        Rejection::NoBerth,
        Rejection::NoSuchProposal,
        Rejection::IslandRefused,
        Rejection::MailRefused,
        Rejection::RoundError,
    ];

    for (i, &a) in all_variants.iter().enumerate() {
        // Verify `Copy`, `Clone`, reflexive equality, and `Debug` formatting.
        let copied = a;
        let cloned = a.clone();
        assert_eq!(a, copied);
        assert_eq!(a, cloned);
        assert_debug::<Rejection>();

        for (j, &b) in all_variants.iter().enumerate() {
            if i != j {
                assert_ne!(a, b);
            }
        }
    }
}

#[test]
fn rejection_already_allied_compares_ally_ship_id() {
    // Two `AlreadyAllied` rejections are equal only if they reference the same ally.
    let allied_1 = Rejection::AlreadyAllied { with: ShipId(1) };
    let allied_1_dup = Rejection::AlreadyAllied { with: ShipId(1) };
    let allied_2 = Rejection::AlreadyAllied { with: ShipId(2) };

    assert_eq!(allied_1, allied_1_dup);
    assert_ne!(allied_1, allied_2);
}

#[test]
fn rejection_types_implement_documented_traits() {
    assert_debug::<Rejection>();
    assert_copy::<Rejection>();
    assert_clone::<Rejection>();
    assert_eq_trait::<Rejection>();

    assert_debug::<MailRefused>();
    assert_copy::<MailRefused>();
    assert_clone::<MailRefused>();
    assert_eq_trait::<MailRefused>();

    assert_debug::<RoundError>();
    assert_copy::<RoundError>();
    assert_clone::<RoundError>();
    assert_eq_trait::<RoundError>();
}


