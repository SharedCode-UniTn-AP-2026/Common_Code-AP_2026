use std::fmt::Debug;

use crate::target::with_target;
use crate::{Dir, Fields, LogContext};

/// A protocol message that can be logged.
///
/// The whole `Debug` output is written in the logs, so it must not reveal
/// secrets such as the generation seed or the turn mode.
pub trait Loggable: Debug {
    /// Stable name of the message, written in the `kind` field.
    fn kind(&self) -> &'static str;

    /// Values of this message that can be filtered on.
    fn fields(&self) -> Fields {
        Fields::default()
    }

    /// Writes the message at `DEBUG` level with the standard fields.
    fn log(&self, ctx: LogContext) {
        let Fields {
            action,
            other_ship,
            cell,
            rejection,
            reason,
            island,
            response,
        } = self.fields();
        with_target!(
            ctx.source,
            debug!(
                round = ctx.round,
                ship = ctx.ship.map(|ship| ship.0),
                dir = ctx.dir.map(Dir::as_str),
                kind = self.kind(),
                action,
                other_ship,
                cell_q = cell.map(|(q, _)| q),
                cell_r = cell.map(|(_, r)| r),
                rejection,
                reason,
                island,
                response,
                msg = ?self,
                "message"
            )
        );
    }
}
