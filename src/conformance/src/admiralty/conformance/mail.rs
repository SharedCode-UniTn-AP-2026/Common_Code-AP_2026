use super::all::require;
use super::helpers::harness::run;
use super::helpers::ships::mail_text;
use super::helpers::{MODES, POST, fail};
use crate::admiralty::Admiralty;
use messages::harness_prelude::{AdmiraltyToShip, Letter};
use shared::{Params, ShipId};

const SENDER: ShipId = ShipId(0);
const ADDRESSEE: ShipId = ShipId(1);

/// A letter is relayed only to its addressee, with the sender stamped by the Admiralty, in the
/// `RoundResult` of the round it was sent in, with its text unchanged (**Protocol 9.1**). Delivery
/// itself is not required: Protocol 9.1 does not guarantee it. The record keeps each relayed letter
/// with its sender's turn (**Protocol 12.4**).
///
/// # Panics
///
/// Panics if `params` is below the suite's minimums, or if the check fails.
pub fn mail<A: Admiralty>(params: Params) {
    require(&params);
    for mode in MODES {
        let run = run::<A>(&POST, params, mode);
        for ship in ShipId::ALL {
            for message in &run.transcripts[usize::from(ship.0)] {
                let AdmiraltyToShip::RoundResult { round, inbox, .. } = message else {
                    continue;
                };
                for letter in inbox {
                    if ship != ADDRESSEE {
                        fail(&run, ship, "no letters (none was sent to this Ship)", letter);
                    }
                    if letter.from != SENDER || letter.round != *round || letter.text != mail_text(*round, SENDER) {
                        fail(
                            &run,
                            ship,
                            &format!("a letter from Ship 0 sent in round {round} with its text unchanged"),
                            letter,
                        );
                    }
                }
            }
        }
        for turn in run.record.turns.iter().filter(|turn| turn.ship == SENDER) {
            let sent = Letter {
                to: ADDRESSEE,
                clues: Vec::new(),
                text: mail_text(turn.round, SENDER),
            };
            if turn.letters != [sent] {
                fail(&run, SENDER, "the letter it sent recorded with its turn", turn);
            }
        }
    }
}
