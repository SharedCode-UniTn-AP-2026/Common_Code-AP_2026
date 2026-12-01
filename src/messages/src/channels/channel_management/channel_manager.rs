pub trait ChannelManager {
    /// Returns the maximum capacity of the channels used for communication between the Admiralty and the Ships or the Cartographer.
    fn get_channel_capacity(&self) -> usize;

    /// Sets the maximum time (in milliseconds) allowed for a ship to respond to a message from the Admiralty.
    fn set_response_deadline(&mut self, response_deadline: u64);

    /// Returns the maximum time (in milliseconds) allowed for a ship to respond to a message from the Admiralty.
    fn get_response_deadline(&self) -> u64;
}
