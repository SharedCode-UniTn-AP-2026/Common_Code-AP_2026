use shared::{Round, ShipId};

/// Who writes the log, used to choose the `tracing` target
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// The referee, logs as `admiralty`
    Admiralty,
    /// The game rules, logs as `chart`
    Chart,
    /// The spectator, logs as `cartographer`
    Cartographer,
    /// A ship, logs as `ship::<id>`, or `ship::unknown` if the id is not 0..=5
    Ship(ShipId),
}

/// Whether the logging component sent or received the message
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    /// Message sent
    Send,
    /// Message received
    Recv,
}

impl Dir {
    /// Returns `send` or `recv`, the value of the `dir` field
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Dir::Send => "send",
            Dir::Recv => "recv",
        }
    }
}

/// Information added to every message log
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LogContext {
    /// Who writes the log
    pub source: Source,
    /// Current round, `None` if there is none
    pub round: Option<Round>,
    /// Sent or received, `None` for what does not travel on a channel
    pub dir: Option<Dir>,
    /// Ship involved, if any
    pub ship: Option<ShipId>,
}

impl LogContext {
    /// A context with only the source: no round, direction or ship.
    #[must_use]
    pub fn new(source: Source) -> Self {
        LogContext {
            source,
            round: None,
            dir: None,
            ship: None,
        }
    }
}

/// Values that can be filtered on. A `None` field is not written.
///
/// String values are the names of the enum variants, such as `Moor`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Fields {
    /// Name of the action, such as `Moor`
    pub action: Option<&'static str>,
    /// Number of the second ship involved: the one bombarded, allied with,
    /// that fired the shot or that occupies the cell
    pub other_ship: Option<u8>,
    /// Cell involved, as `(q, r)`, written as `cell_q` and `cell_r`
    pub cell: Option<(i32, i32)>,
    /// Name of the rejection, such as `NotMoored`
    pub rejection: Option<&'static str>,
    /// Why a ship's game ended, such as `HitRock` or `Shot`
    pub reason: Option<&'static str>,
    /// Number of the island involved
    pub island: Option<u8>,
    /// Name of the island's answer, such as `Refused`
    pub response: Option<&'static str>,
}
