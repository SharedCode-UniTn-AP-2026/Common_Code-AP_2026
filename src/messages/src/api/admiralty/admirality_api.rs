use crossbeam_channel::{RecvError, RecvTimeoutError, TryRecvError, TrySendError};
use geometry::Map;
use shared::ShipId;
use std::time::Instant;

use crate::{
    api::admiralty::{AdmiraltyChannelManager, OpenRound, admirality_definitions::AdmiraltyMessageManager},
    messages::{
        communication_utils::CommsOutcome,
        message_types::{AdmiraltyToCartographer, AdmiraltyToShip, CartographerToAdmiralty, ShipToAdmiralty},
    },
};

impl<T: Map + Clone + PartialEq + Send> AdmiraltyMessageManager<T> for AdmiraltyChannelManager<T> {
    fn send_to_ship(&mut self, ship_id: ShipId, message: AdmiraltyToShip<T>) -> CommsOutcome<AdmiraltyToShip<T>> {
        if let Some(channel) = self.ship_channels.get(&ship_id) {
            let open_round = OpenRound::starting_now(&message);
            match channel.tx.try_send(message) {
                Ok(()) => {
                    if let Some(open_round) = open_round {
                        self.open_rounds.insert(ship_id, open_round);
                    }
                    CommsOutcome::Success(None)
                }
                Err(TrySendError::Full(_)) => {
                    println!("Channel to ship {ship_id:?} is full. Message dropped.");
                    CommsOutcome::Full
                }
                Err(TrySendError::Disconnected(_)) => {
                    println!("Channel to ship {ship_id:?} is disconnected.");
                    self.remove_ship(ship_id);
                    CommsOutcome::NonExistent
                }
            }
        } else {
            println!("Tried to send message to ship with the non-existing id : {ship_id:?}. ");
            CommsOutcome::NonExistent
        }
    }

    fn receive_from_ship(&mut self, ship_id: ShipId) -> CommsOutcome<ShipToAdmiralty> {
        let Some(channel) = self.ship_channels.get(&ship_id) else {
            println!("Tried to receive message from ship with the non-existing id : {ship_id:?}. ");
            return CommsOutcome::NonExistent;
        };
        let open_round = self.open_rounds.remove(&ship_id);
        let deadline = open_round.map_or_else(Instant::now, |open_round| open_round.deadline);

        loop {
            match channel.rx.recv_deadline(deadline) {
                Ok(message) => {
                    let ShipToAdmiralty::Submit { round, .. } = &message;
                    if open_round.is_some_and(|open_round| open_round.round == *round) {
                        return CommsOutcome::Success(Some(message));
                    }
                    println!("Discarded submission for round {round} from ship {ship_id:?}, that round is not open.");
                }
                Err(RecvTimeoutError::Timeout) => return CommsOutcome::TimeOut,
                Err(RecvTimeoutError::Disconnected) => {
                    println!("Channel from ship {ship_id:?} is disconnected. ");
                    self.remove_ship(ship_id);
                    return CommsOutcome::NonExistent;
                }
            }
        }
    }

    fn send_to_cartographer(&mut self, message: AdmiraltyToCartographer) -> CommsOutcome<AdmiraltyToCartographer> {
        let Some(channel) = &self.cartographer_channel else {
            return CommsOutcome::NonExistent;
        };
        match channel.tx.try_send(message) {
            Ok(()) => CommsOutcome::Success(None),
            Err(TrySendError::Full(_)) => {
                println!("Channel to cartographer is full. Message dropped.");
                CommsOutcome::Full
            }
            Err(TrySendError::Disconnected(_)) => self.disconnect_cartographer(),
        }
    }

    fn try_receive_from_cartographer(&mut self) -> CommsOutcome<CartographerToAdmiralty> {
        let Some(channel) = &self.cartographer_channel else {
            return CommsOutcome::NonExistent;
        };
        match channel.rx.try_recv() {
            Ok(message) => CommsOutcome::Success(Some(message)),
            Err(TryRecvError::Empty) => CommsOutcome::Success(None),
            Err(TryRecvError::Disconnected) => self.disconnect_cartographer(),
        }
    }

    fn wait_receive_from_cartographer(&mut self) -> CommsOutcome<CartographerToAdmiralty> {
        let Some(channel) = &self.cartographer_channel else {
            return CommsOutcome::NonExistent;
        };
        match channel.rx.recv() {
            Ok(message) => CommsOutcome::Success(Some(message)),
            Err(RecvError) => self.disconnect_cartographer(),
        }
    }
}

impl<T: Map + Clone + PartialEq + Send> AdmiraltyChannelManager<T> {
    fn disconnect_cartographer<M>(&mut self) -> CommsOutcome<M> {
        println!("Channel to cartographer is disconnected. The game continues without it.");
        self.cartographer_channel = None;
        CommsOutcome::NonExistent
    }
}
