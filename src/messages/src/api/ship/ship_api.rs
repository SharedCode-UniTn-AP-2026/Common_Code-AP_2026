use crossbeam_channel::TrySendError;
use geometry::Map;
use logging::{Dir, Fields, Loggable, Source, warn};

use crate::{
    api::{
        log_context,
        ship::{
            CommsOutcome,
            ship_definitions::{ShipChannelManager, ShipMessageManager},
        },
    },
    channels::channel_types::SentSubmission,
    messages::message_types::{AdmiraltyToShip, ShipToAdmiralty},
};

impl<T: Map + Clone + PartialEq + Send> ShipMessageManager<T> for ShipChannelManager<T> {
    fn send_to_admiralty(&self, message: ShipToAdmiralty) -> CommsOutcome<ShipToAdmiralty> {
        let ctx = log_context(
            Source::Ship(self.ship_id),
            Dir::Send,
            Some(message.round()),
            Some(self.ship_id),
        );
        message.log(ctx);
        match self.admiralty_channel.tx.try_send(SentSubmission::now(message)) {
            Ok(()) => CommsOutcome::Success(None),
            Err(TrySendError::Full(_)) => {
                warn(ctx, Fields::default(), "Channel to admiralty is full. Message dropped.");
                CommsOutcome::Full
            }
            Err(TrySendError::Disconnected(_)) => {
                warn(ctx, Fields::default(), "Channel to admiralty is disconnected.");
                CommsOutcome::NonExistent
            }
        }
    }

    fn receive_from_admiralty(&self) -> CommsOutcome<AdmiraltyToShip<T>> {
        let mut ctx = log_context(Source::Ship(self.ship_id), Dir::Recv, None, Some(self.ship_id));
        let Ok(message) = self.admiralty_channel.rx.recv() else {
            warn(ctx, Fields::default(), "Channel from admiralty is disconnected.");
            return CommsOutcome::NonExistent;
        };
        ctx.round = message.round();
        message.log(ctx);
        CommsOutcome::Success(Some(message))
    }
}
