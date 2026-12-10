//! Common interface for communication channel configuration.
//!
//! This module defines the operations required to access channel
//! capacity.

/// Defines a common interface for managing communication channel settings.
///
/// Implementing this trait provides a consistent way to access channel
/// capacity across channel managers.
pub trait CapacityManager {
    /// Returns the maximum number of messages that each communication
    /// channel can buffer.
    ///
    /// This capacity applies to the channels connecting the Admiralty
    /// with the Ships and the Cartographer.
    ///
    /// # Returns
    ///
    /// The configured channel buffer capacity.
    fn get_channel_capacity(&self) -> usize;
}
