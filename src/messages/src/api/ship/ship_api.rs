use crossbeam_channel::TrySendError;
use geometry::Map;

use crate::{
    api::ship::{
        CommsOutcome,
        ship_definitions::{ShipChannelManager, ShipMessageManager},
    },
    messages::message_types::{AdmiraltyToShip, ShipToAdmiralty},
};

impl<T: Map + Clone + PartialEq + Send> ShipMessageManager<T> for ShipChannelManager<T> {
    fn send_to_admiralty(&self, message: ShipToAdmiralty) -> CommsOutcome<ShipToAdmiralty> {
        match self.admiralty_channel.tx.try_send(message) {
            Ok(()) => CommsOutcome::Success(None),
            Err(TrySendError::Full(_)) => {
                println!("Channel to admiralty is full. Message dropped.");
                CommsOutcome::Full
            }
            Err(TrySendError::Disconnected(_)) => {
                println!("Channel to admiralty is disconnected.");
                CommsOutcome::NonExistent
            }
        }
    }

    fn receive_from_admiralty(&self) -> CommsOutcome<AdmiraltyToShip<T>> {
        let Ok(message) = self.admiralty_channel.rx.recv() else {
            println!("Channel from admiralty is disconnected.");
            return CommsOutcome::NonExistent;
        };
        CommsOutcome::Success(Some(message))
    }
}
