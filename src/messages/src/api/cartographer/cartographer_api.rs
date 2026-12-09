use std::time::Duration;

use crossbeam_channel::{RecvTimeoutError, TryRecvError, TrySendError};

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
            Err(TryRecvError::Empty) => match self.admiralty_channel.rx.recv_timeout(Duration::from_millis(50)) {
                Ok(message) => CommsOutcome::Success(Some(message)),
                Err(RecvTimeoutError::Timeout) => {
                    println!(
                        "Message from admiralty was not received within 50ms. This can mean the admiralty is hanging."
                    );
                    CommsOutcome::TimeOut
                }
                Err(RecvTimeoutError::Disconnected) => {
                    println!("Channel from admiralty is disconnected.");
                    CommsOutcome::NonExistent
                }
            },
        }
    }

    fn wait_receive_from_admiralty(&self) -> CommsOutcome<AdmiraltyToCartographer> {
        loop {
            match self.admiralty_channel.rx.recv_timeout(Duration::from_millis(500)) {
                Ok(message) => {
                    break CommsOutcome::Success(Some(message));
                }
                Err(RecvTimeoutError::Timeout) => {
                    println!(
                        "Message from admiralty not received within 500ms, waiting again. The admiralty might be hanging"
                    );
                }
                Err(RecvTimeoutError::Disconnected) => {
                    break CommsOutcome::NonExistent;
                }
            }
        }
    }
}
