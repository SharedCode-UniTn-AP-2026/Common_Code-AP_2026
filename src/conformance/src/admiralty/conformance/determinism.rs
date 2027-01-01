use super::all::require;
use super::helpers::harness::run;
use super::helpers::{MODES, POST, fail};
use crate::admiralty::Admiralty;
use shared::{Params, ShipId};

/// Two games with the same seed, `Params`, mode and Ships return equal `Outcome`s and equal game
/// records, and the record holds the inputs it was played with (**Protocol 12.4**).
///
/// # Panics
///
/// Panics if `params` is below the suite's minimums, or if the check fails.
pub fn determinism<A: Admiralty>(params: Params) {
    require(&params);
    for mode in MODES {
        let first = run::<A>(&POST, params, mode);
        let second = run::<A>(&POST, params, mode);
        let record = &first.record;
        if (record.seed, record.params, record.mode) != (POST.seed, params, mode) {
            fail(
                &first,
                ShipId(0),
                "a record of the game's seed, Params and mode",
                (record.seed, record.params, record.mode),
            );
        }
        if first.outcome != second.outcome {
            fail(
                &second,
                ShipId(0),
                &format!("the outcome of the first run, {:?}", first.outcome),
                &second.outcome,
            );
        }
        if let Some((a, b)) = record.turns.iter().zip(&second.record.turns).find(|(a, b)| a != b) {
            fail(&second, b.ship, &format!("the first run's turn {a:?}"), b);
        }
        if record.turns.len() != second.record.turns.len() {
            fail(
                &second,
                ShipId(0),
                &format!("{} recorded turns, as in the first run", record.turns.len()),
                second.record.turns.len(),
            );
        }
    }
}
