use ap_2026_common_code_messages::harness_prelude::*;
use geometry::DefaultMap;
use shared::{Round, TurnToken};

pub fn round_open(round: Round, deadline_ms: u32) -> AdmiraltyToShip<DefaultMap> {
    AdmiraltyToShip::RoundOpen {
        round,
        deadline_ms,
        view: TODO,
        token: TurnToken::new(u64::from(round)),
    }
}

pub fn submit(round: Round, nonce: u64) -> ShipToAdmiralty {
    ShipToAdmiralty::Submit {
        round,
        token: TurnToken::new(nonce),
        action: Action::Hold,
        outbox: vec![],
    }
}
