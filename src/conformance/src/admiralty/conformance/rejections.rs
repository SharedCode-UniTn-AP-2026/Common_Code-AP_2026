use super::all::require;
use super::helpers::harness::run;
use super::helpers::{HOSTILE, MODES, fail};
use crate::admiralty::Admiralty;
use messages::harness_prelude::{Action, AdmiraltyToShip, EndReason};
use shared::{Params, Round, ShipId};
use views::{MailRefused, Rejection, RoundError};

/// The rejection each `HOSTILE` Ship must get in `round`.
fn expected(ship: ShipId, round: Round) -> Option<Rejection> {
    match ship.0 {
        0 => Some(Rejection::NotANeighbour),
        1 if round > 1 => Some(Rejection::RoundError(RoundError::StaleToken)),
        2 => Some(Rejection::MailRefused(MailRefused::TooMuchMessages)),
        3 => Some(Rejection::MailRefused(MailRefused::TooMuchClues)),
        4 => Some(Rejection::MailRefused(MailRefused::TooMuchCharacters)),
        _ => None,
    }
}

/// A submission the Admiralty must refuse is answered in that round's `RoundResult`, is recorded as
/// `Hold` with no letters, and does not stop the game (**Protocol 9.1, 11.1, 11.2**):
///
/// - an action the Chart refuses carries the Chart's `Rejection`;
/// - a replayed token from an earlier round carries `RoundError::StaleToken`;
/// - more than `MAX_LETTERS` letters, `MAX_CLUES` Clues or `MAX_CHARACTERS` characters carries
///   `MailRefused::TooMuchMessages`, `TooMuchClues` or `TooMuchCharacters`.
///
/// Wrong-round submissions are not checked: the messages crate discards them before the Admiralty
/// sees them (Protocol 7.3), although Protocol 11.1 lists `RoundError::WrongRound`.
///
/// # Panics
///
/// Panics if `params` is below the suite's minimums, or if the check fails.
pub fn rejections<A: Admiralty>(params: Params) {
    require(&params);
    for mode in MODES {
        let run = run::<A>(&HOSTILE, params, mode);
        for ship in ShipId::ALL {
            for message in &run.transcripts[usize::from(ship.0)] {
                match message {
                    AdmiraltyToShip::RoundResult { round, rejected, .. } if *rejected != expected(ship, *round) => {
                        fail(
                            &run,
                            ship,
                            &format!("rejected: {:?} in round {round}", expected(ship, *round)),
                            rejected,
                        );
                    }
                    AdmiraltyToShip::GameOver { reason, .. } if *reason != EndReason::RoundCap => {
                        fail(&run, ship, "the game to reach the round cap", reason);
                    }
                    _ => {}
                }
            }
            for turn in run.record.turns.iter().filter(|turn| turn.ship == ship) {
                if expected(ship, turn.round).is_some() && (turn.action != Action::Hold || !turn.letters.is_empty()) {
                    fail(&run, ship, "a rejected turn recorded as Hold with no letters", turn);
                }
            }
        }
    }
}
