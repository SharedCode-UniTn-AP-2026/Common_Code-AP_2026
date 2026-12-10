use crossbeam_channel::{RecvError, TryRecvError, TrySendError};

use crate::{
    api::{
        cartographer::cartographer_definitions::{CartographerChannelManager, CartographerMessageManager},
        ship::CommsOutcome,
    },
    messages::message_types::{AdmiraltyToCartographer, CartographerToAdmiralty},
};

impl CartographerMessageManager for CartographerChannelManager {
    fn send_to_admiralty(&self, message: CartographerToAdmiralty) -> CommsOutcome<CartographerToAdmiralty> {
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

    fn try_receive_from_admiralty(&self) -> CommsOutcome<AdmiraltyToCartographer> {
        match self.admiralty_channel.rx.try_recv() {
            Ok(message) => CommsOutcome::Success(Some(message)),
            Err(TryRecvError::Disconnected) => {
                println!("Channel from admiralty is disconnected.");
                CommsOutcome::NonExistent
            }
            Err(TryRecvError::Empty) => match self.admiralty_channel.rx.try_recv() {
                Ok(message) => CommsOutcome::Success(Some(message)),
                Err(TryRecvError::Empty) => CommsOutcome::Success(None),
                Err(TryRecvError::Disconnected) => {
                    println!("Channel from admiralty is disconnected.");
                    CommsOutcome::NonExistent
                }
            },
        }
    }

    fn wait_receive_from_admiralty(&self) -> CommsOutcome<AdmiraltyToCartographer> {
        match self.admiralty_channel.rx.recv() {
            Ok(message) => CommsOutcome::Success(Some(message)),
            Err(RecvError) => CommsOutcome::NonExistent,
        }
    }
}
