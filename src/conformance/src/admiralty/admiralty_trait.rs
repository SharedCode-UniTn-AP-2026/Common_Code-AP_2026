use super::GameRecord;
use crate::{Chart, GenError};
use geometry::{Cell, DefaultMap, Map};
use messages::harness_prelude::AdmiraltyChannelManager;
use messages::messages::info_types::Outcome;
use shared::{Params, Seed, TurnMode};

/// The referee of one game, as the conformance suite sees it.
///
/// The suite calls [`play`](Admiralty::play) on a thread of its own, once per scenario and turn
/// mode, and checks what the six Ships received and what `play` returned. It checks that the
/// Admiralty:
///
/// - sends every Ship `Welcome` before anything else (**Protocol 5.2**);
/// - opens each round with one `RoundOpen` per afloat Ship and answers with one `RoundResult` for
///   the same round; a Ship that misses the deadline plays `Hold` (**Protocol 7.1, 7.2**);
/// - shows each Ship its own view, as the Chart gives it when the round opens (**Protocol 7.2, 13.6**);
/// - refuses a stale token with `Rejection::RoundError` and too much mail with
///   `Rejection::MailRefused`, and keeps playing (**Protocol 9.1, 11.1, 11.2**);
/// - stamps every delivered letter with its real sender and the round it was sent in
///   (**Protocol 9.1**);
/// - sends a Ship `GameOver` directly after the `apply` that sinks it, or that ends the game by a
///   correct declaration, with no `RoundResult` for that round; and every Ship exactly one
///   `GameOver`, last (**Protocol 7.1**);
/// - calls `Chart::apply` directly after the `Chart::validate` that produced its action
///   (**Protocol 7.2, 8.1**);
/// - returns equal results for equal inputs (**Protocol 12.4**).
///
/// The type must be `'static` because the suite runs it on a spawned thread.
pub trait Admiralty: 'static {
    /// Plays one whole game and returns how it ended.
    ///
    /// The Admiralty builds the Chart with `C::generate(seed, &params)`, sends each Ship a
    /// `Welcome` whose map is [`welcome_map`] of the Chart's map, plays rounds in `mode` until the
    /// Chart reports an outcome, and returns that outcome with the game record. It must return
    /// once every Ship has had its `GameOver` or has disconnected; `channels` is dropped then, which
    /// is how the Ships learn that nothing more will come.
    ///
    /// # Errors
    ///
    /// Returns the [`GenError`] of `C::generate` when the Chart cannot be built.
    fn play<C: Chart>(
        seed: Seed,
        params: Params,
        mode: TurnMode,
        channels: AdmiraltyChannelManager<DefaultMap>,
    ) -> Result<(Outcome, GameRecord), GenError>;
}

/// Copies any map into the [`DefaultMap`] that `Welcome` carries.
///
/// The result has the same radius and the same terrain on every cell.
///
/// # Panics
///
/// Panics if `map` reports no terrain for a cell within its own radius, or if its radius is too
/// large for a [`DefaultMap`]; either means `map` breaks the [`Map`] contract.
#[must_use]
pub fn welcome_map(map: &impl Map) -> DefaultMap {
    let radius = map.radius();
    let cells = Cell { q: 0, r: 0 }.disc(radius).map(|cell| {
        let terrain = map
            .terrain(cell)
            .expect("a map has terrain on every cell within its radius");
        (cell, terrain)
    });
    DefaultMap::try_new(radius, cells).expect("a map's own radius and cells form a valid DefaultMap")
}
