//! Scripted Ships: each answers `RoundOpen` at once or never, so no result depends on timing
//! within the deadline.

use clues::Clue;
use geometry::{Cell, DefaultMap};
use messages::harness_prelude::{
    Action, AdmiraltyToShip, CommsOutcome, Letter, MAX_CHARACTERS, MAX_CLUES, MAX_LETTERS, ShipChannelManager,
    ShipMessageManager, ShipToAdmiralty,
};
use shared::{Round, ShipId, TurnToken};

/// What a scripted Ship does each round.
#[derive(Clone, Copy)]
pub(crate) enum Script {
    /// Answers at once with the action for the round, the right round and token, and no mail.
    OnTime(fn(Round) -> Action),
    /// Never answers.
    Silent,
    /// Its endpoints are dropped before the game starts.
    Dead,
    /// Answers round 1 correctly, and every later round with the previous round's token.
    StaleToken,
    /// Answers with `Hold` and `MAX_LETTERS + 1` letters.
    TooManyLetters,
    /// Answers with `Hold` and one letter of `MAX_CLUES + 1` Clues.
    TooManyClues,
    /// Answers with `Hold` and one letter of `MAX_CHARACTERS + 1` ASCII characters.
    TooManyCharacters,
    /// Answers with `Hold` and one letter to the given Ship, text [`mail_text`].
    Mailer(ShipId),
}

impl std::fmt::Debug for Script {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            // A function pointer prints as an address; name the variant only.
            Script::OnTime(_) => f.write_str("OnTime"),
            Script::Silent => f.write_str("Silent"),
            Script::Dead => f.write_str("Dead"),
            Script::StaleToken => f.write_str("StaleToken"),
            Script::TooManyLetters => f.write_str("TooManyLetters"),
            Script::TooManyClues => f.write_str("TooManyClues"),
            Script::TooManyCharacters => f.write_str("TooManyCharacters"),
            Script::Mailer(to) => write!(f, "Mailer({})", to.0),
        }
    }
}

/// Plays `Hold` every round.
pub(crate) const HOLD: Script = Script::OnTime(|_| Action::Hold);

/// The text a [`Script::Mailer`] Ship sends in `round`.
pub(crate) fn mail_text(round: Round, from: ShipId) -> String {
    format!("r{round} from {}", from.0)
}

/// Plays `script` as `ship` until the Admiralty's endpoints are dropped, and returns every message
/// received, in order.
pub(crate) fn sail(
    script: Script,
    ship: ShipId,
    channels: &ShipChannelManager<DefaultMap>,
) -> Vec<AdmiraltyToShip<DefaultMap>> {
    let mut received = Vec::new();
    let mut previous: Option<TurnToken> = None;
    while let CommsOutcome::Success(Some(message)) = channels.receive_from_admiralty() {
        if let AdmiraltyToShip::RoundOpen { round, token, .. } = &message
            && let Some(submission) = answer(script, ship, *round, token, &mut previous)
        {
            // A refused send is the Admiralty's business: the round then plays as a missed one.
            let _ = channels.send_to_admiralty(submission);
        }
        received.push(message);
    }
    received
}

fn answer(
    script: Script,
    ship: ShipId,
    round: Round,
    token: &TurnToken,
    previous: &mut Option<TurnToken>,
) -> Option<ShipToAdmiralty> {
    let letter = |to: ShipId, clues: Vec<Clue>, text: String| Letter { to, clues, text };
    let (token, action, outbox) = match script {
        Script::Silent | Script::Dead => return None,
        Script::OnTime(plan) => (token.clone(), plan(round), Vec::new()),
        Script::StaleToken => {
            let stale = previous.replace(token.clone()).unwrap_or_else(|| token.clone());
            (stale, Action::Hold, Vec::new())
        }
        Script::TooManyLetters => (
            token.clone(),
            Action::Hold,
            vec![letter(ShipId(0), Vec::new(), String::new()); MAX_LETTERS + 1],
        ),
        Script::TooManyClues => {
            let clue = Clue::Within {
                centre: Cell { q: 0, r: 0 },
                radius: 0,
            };
            (
                token.clone(),
                Action::Hold,
                vec![letter(ShipId(0), vec![clue; MAX_CLUES + 1], String::new())],
            )
        }
        Script::TooManyCharacters => (
            token.clone(),
            Action::Hold,
            vec![letter(ShipId(0), Vec::new(), "x".repeat(MAX_CHARACTERS + 1))],
        ),
        Script::Mailer(to) => (
            token.clone(),
            Action::Hold,
            vec![letter(to, Vec::new(), mail_text(round, ship))],
        ),
    };
    Some(ShipToAdmiralty::Submit {
        round,
        token,
        action,
        outbox,
    })
}
