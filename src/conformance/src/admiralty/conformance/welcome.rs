use super::all::require;
use super::helpers::harness::run;
use super::helpers::stub_chart::{stub_map, stub_weather_seed};
use super::helpers::{CALM, MODES, fail};
use crate::admiralty::Admiralty;
use messages::harness_prelude::AdmiraltyToShip;
use shared::{Params, ShipId};

/// Every Ship's first message is `Welcome` with its own `ShipId`, the full roster, the game's
/// `Params`, the Chart's map, and the Chart's weather seed, which is not the generation seed
/// (**Protocol 5.2**).
///
/// # Panics
///
/// Panics if `params` is below the suite's minimums, or if the check fails.
pub fn welcome<A: Admiralty>(params: Params) {
    require(&params);
    let map = stub_map(params.archipelago_radius).expect("require keeps the radius valid");
    for mode in MODES {
        let run = run::<A>(&CALM, params, mode);
        let weather_seed = stub_weather_seed(CALM.seed);
        for ship in ShipId::ALL {
            match run.transcripts[usize::from(ship.0)].first() {
                Some(AdmiraltyToShip::Welcome {
                    ship: to,
                    roster,
                    params: sent,
                    map: sent_map,
                    weather_seed: sent_seed,
                }) => {
                    if *to != ship {
                        fail(&run, ship, "Welcome for this Ship", to);
                    }
                    if *roster != ShipId::ALL {
                        fail(&run, ship, "the roster of all six Ships", roster);
                    }
                    if *sent != params {
                        fail(&run, ship, "the game's Params", sent);
                    }
                    if *sent_map != map {
                        fail(&run, ship, "the Chart's map", "a different map");
                    }
                    if *sent_seed != weather_seed {
                        fail(
                            &run,
                            ship,
                            "the Chart's weather seed, not the generation seed",
                            sent_seed,
                        );
                    }
                }
                other => fail(&run, ship, "Welcome as the first message", other),
            }
        }
    }
}
