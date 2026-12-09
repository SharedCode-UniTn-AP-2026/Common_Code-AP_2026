use std::time::Duration;

use crossbeam_channel::{RecvTimeoutError, TryRecvError, TrySendError};
use geometry::Map;

use crate::{
    api::ship::{
        CommsOutcome,
        ship::{ShipChannelManager, ShipMessageManager},
    },
    messages::message_types::{AdmiraltyToShip, ShipToAdmiralty},
};

impl<T: Map + Clone + PartialEq + Send> ShipMessageManager<T> for ShipChannelManager<T> {
    fn send_to_admiralty(&self, message: ShipToAdmiralty) -> CommsOutcome<ShipToAdmiralty> {
        match self.admiralty_channel.tx.try_send(message) {
            Ok(_) => CommsOutcome::Success(None),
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
        match self.admiralty_channel.rx.try_recv() {
            Ok(message) => CommsOutcome::Success(Some(message)),
            Err(TryRecvError::Disconnected) => {
                println!("Channel from admiralty is disconnected.");
                CommsOutcome::NonExistent
            }
            Err(TryRecvError::Empty) => match self.admiralty_channel.rx.recv_timeout(Duration::from_millis(500)) {
                Ok(message) => CommsOutcome::Success(Some(message)),
                Err(RecvTimeoutError::Timeout) => {
                    println!(
                        "Message from admiralty was not received within 500ms. This can mean the admiralty is hanging."
                    );
                    CommsOutcome::TimeOut
                }
                Err(RecvTimeoutError::Disconnected) => {
                    println!("Channel from admiralty is disconnected. ");
                    CommsOutcome::NonExistent
                }
            },
        }
    }
}
