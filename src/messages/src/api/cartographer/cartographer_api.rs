use std::time::Duration;

use crossbeam_channel::{RecvTimeoutError, TryRecvError, TrySendError};

use crate::{
    api::{
        cartographer::cartographer::{CartographerChannelManager, CartographerMessageManager},
        ship::CommsOutcome,
    },
    messages::message_types::{AdmiraltyToCartographer, CartographerToAdmiralty},
};

impl CartographerMessageManager for CartographerChannelManager {
    fn send_to_admiralty(&self, message: CartographerToAdmiralty) -> CommsOutcome<CartographerToAdmiralty> {
        match self.admiralty_channel.tx.try_send(message) {
            Ok(_) => CommsOutcome::Success(None),
            Err(TrySendError::Full(_)) => {
                println!("Channel to admiralty is full. Message dropped.");
                CommsOutcome::Full
            }
            Err(TrySendError::Disconnected(_)) => {
                panic!("Channel to admiralty is disconnected. This should never happen.");
            }
        }
    }

    fn receive_from_admiralty(&self) -> CommsOutcome<AdmiraltyToCartographer> {
        match self.admiralty_channel.rx.try_recv() {
            Ok(message) => CommsOutcome::Success(Some(message)),
            Err(TryRecvError::Disconnected) => {
                panic!("Channel from admiralty is disconnected. This should never happen.");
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
                    panic!("Channel from admiralty is disconnected. This should never happen.");
                }
            },
        }
    }
}
