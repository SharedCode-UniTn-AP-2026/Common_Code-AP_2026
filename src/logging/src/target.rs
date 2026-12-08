//! The only place where the targets are written.

/// Calls a `tracing` macro with the constant target of `source`.
macro_rules! with_target {
    ($source:expr, $mac:ident!($($args:tt)*)) => {{
        use $crate::Source;
        use shared::ShipId;
        match $source {
            Source::Admiralty => tracing::$mac!(target: "admiralty", $($args)*),
            Source::Chart => tracing::$mac!(target: "chart", $($args)*),
            Source::Cartographer => tracing::$mac!(target: "cartographer", $($args)*),
            Source::Ship(ShipId(0)) => tracing::$mac!(target: "ship::0", $($args)*),
            Source::Ship(ShipId(1)) => tracing::$mac!(target: "ship::1", $($args)*),
            Source::Ship(ShipId(2)) => tracing::$mac!(target: "ship::2", $($args)*),
            Source::Ship(ShipId(3)) => tracing::$mac!(target: "ship::3", $($args)*),
            Source::Ship(ShipId(4)) => tracing::$mac!(target: "ship::4", $($args)*),
            Source::Ship(ShipId(5)) => tracing::$mac!(target: "ship::5", $($args)*),
            Source::Ship(_) => tracing::$mac!(target: "ship::unknown", $($args)*),
        }
    }};
}

pub(crate) use with_target;
