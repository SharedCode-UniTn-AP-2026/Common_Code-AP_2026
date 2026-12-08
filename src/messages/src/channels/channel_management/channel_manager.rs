//! Common interface for communication channel configuration.
//!
//! This module defines the operations required to access channel
//! capacity and manage response deadlines.

/// Defines a common interface for managing communication channel settings.
///
/// Implementing this trait provides a consistent way to access channel
/// capacity and configure response deadlines across channel managers.
pub trait CapacityManager {
    /// Returns the maximum number of messages that each communication
    /// channel can buffer.
    ///
    /// This capacity applies to the channels connecting the Admiralty
    /// with the Ships and the Cartographer.
    fn get_channel_capacity(&self) -> usize;
}

pub trait DeadlineManager {
    /// Updates the maximum time allowed for a Ship to respond
    /// to a message from the Admiralty.
    ///
    /// # Arguments
    ///
    /// * `response_deadline` - The new response deadline in milliseconds.
    fn set_response_deadline(&mut self, response_deadline: u64);

    /// Returns the currently configured response deadline in milliseconds.
    ///
    /// This value represents the maximum time allowed for a Ship
    /// to respond to a message from the Admiralty.
    fn get_response_deadline(&self) -> u64;
}
