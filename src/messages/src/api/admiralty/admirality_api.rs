use crossbeam_channel::{RecvError, RecvTimeoutError, TryRecvError, TrySendError};
use geometry::Map;
use shared::ShipId;
use std::time::Instant;

use crate::{
    api::admiralty::{AdmiraltyChannelManager, OpenRound, admirality::AdmiraltyMessageManager},
    messages::{
        communication_utils::CommsOutcome,
        message_types::{AdmiraltyToCartographer, AdmiraltyToShip, CartographerToAdmiralty, ShipToAdmiralty},
    },
};

impl<T: Map + Clone + PartialEq + Send> AdmiraltyMessageManager<T> for AdmiraltyChannelManager<T> {
    /// Sends a message to every ship.
    ///
    /// If a ship results "disconnected" it gets removed from the BTreeMap of memorized (ShipId, AdmiraltyToShipChannel).
    fn broadcast_to_ship(&mut self, message: AdmiraltyToShip<T>) {
        let open_round = OpenRound::starting_now(&message);
        let mut disconneted_ships: Vec<ShipId> = vec![];
        for (id, channel) in &self.ship_channels {
            if let Some(message_clone) = message.try_clone() {
                match channel.tx.try_send(message_clone) {
                    Ok(()) => {
                        if let Some(open_round) = open_round {
                            self.open_rounds.insert(*id, open_round);
                        }
                    }
                    Err(e) => match e {
                        TrySendError::Full(_) => {
                            //Change to logging
                            println!("Channel to ship {id:?} is full. Message dropped.");
                        }
                        TrySendError::Disconnected(_) => {
                            println!("Channel to ship {id:?} is disconnected.");
                            // Remove the ship from the channel organizer if the channel is disconnected
                            disconneted_ships.push(*id);
                        }
                    },
                }
            } else {
                println!("Failed to clone message for ship {:?}. Message dropped.", id);
                return;
            }
        }
        for id in disconneted_ships {
            self.remove_ship(id);
        }
    }

    /// Sends a message to a ship.
    ///
    /// If a ship results "disconnected" it gets removed from the BTreeMap of memorized (ShipId, AdmiraltyToShipChannel).
    ///
    /// # Returns
    /// - `CommsOutcome::Success(None)` : Message sent
    /// - `CommsOutcome::Full` : Message could not be sent because the channel is full
    /// - `CommsOutcome::NonExistent` : Message could not be sent because either the ShipId has never existed or the corresponding ship has been disconnected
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
            println!(
                "Tried to send message to ship with the non-existing id : {:?}. ",
                ship_id
            );
            CommsOutcome::NonExistent
        }
    }

    /// Recieves the submission of a ship for its open round.
    ///
    /// If a ship results "disconnected" it gets removed from the `BTreeMap` of memorized (`ShipId`, `AdmiraltyToShipChannel`).
    ///
    /// # Returns
    /// - `CommsOutcome::Success(message)` : First submission for the open round. One already queued when the deadline passes is still accepted
    /// - `CommsOutcome::TimeOut` : The deadline has passed, or no round is open for this ship
    /// - `CommsOutcome::NonExistent` : Message could not be recieved because either the `ShipId` has never existed or the corresponding ship has been disconnected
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

    /// Sends a message to the cartographer.
    ///
    /// # Returns
    /// - `CommsOutcome::Success(None)` : Message sent
    /// - `CommsOutcome::Full` : Message could not be sent because the channel is full
    /// - `CommsOutcome::NonExistent` : The cartographer has disconnected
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

    /// Returns the next queued message from the cartographer without waiting.
    ///
    /// # Returns
    /// - `CommsOutcome::Success(Some(message))` : Message recieved
    /// - `CommsOutcome::Success(None)` : No message is queued
    /// - `CommsOutcome::NonExistent` : The cartographer has disconnected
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

    /// Blocks until the cartographer sends a message.
    ///
    /// # Returns
    /// - `CommsOutcome::Success(Some(message))` : Message recieved
    /// - `CommsOutcome::NonExistent` : The cartographer has disconnected, so the game should resume
    fn wait_for_cartographer(&mut self) -> CommsOutcome<CartographerToAdmiralty> {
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
