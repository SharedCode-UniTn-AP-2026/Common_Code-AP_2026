use geometry::Map;
use messages::harness_prelude::{ShipChannelManager, ShipMessageManager};

/// Defines the interface that every Ship implementation must provide.
///
/// A Ship represents an individual participant in the game and communicates
/// with the Admiralty through a [`ShipChannelManager`].
///
/// # Usage
///
/// Implement this trait for a concrete Ship type, specifying the map type
/// supported by that implementation.
///
/// - [`Ship::new`] initializes the Ship with its communication manager.
/// - [`Ship::run`] starts the Ship's execution logic.
///
/// The provided [`ShipChannelManager`] implements [`ShipMessageManager`],
/// allowing the Ship to send messages to and receive messages from the
/// Admiralty without directly handling the underlying communication channels.
///
/// # Generic Parameters
///
/// * `T` - Map implementation used by the game. It must implement [`Map`],
///   [`Clone`], [`PartialEq`], and [`Send`].
///
/// # Example
///
/// ```ignore
/// pub struct MyShip<T: Map + Clone + PartialEq + Send> {
///     channels: ShipChannelManager<T>,
/// }
///
/// impl<T: Map + Clone + PartialEq + Send> Ship<T> for MyShip<T> {
///     fn new(channels: ShipChannelManager<T>) -> Self {
///         Self { channels }
///     }
///
///     fn run(&mut self) {
///         // Receive messages from the Admiralty.
///         let message = self.channels.receive_from_admiralty();
///
///         // Process messages and send submissions as needed.
///     }
/// }
/// ```
pub trait Ship<T: Map + Clone + PartialEq + Send> {
    /// Creates a new Ship instance.
    ///
    /// The communication manager is provided by the game harness and is
    /// already configured for the Ship.
    ///
    /// Implementations should store the manager for subsequent communication.
    ///
    /// # Arguments
    ///
    /// * `channels` - Ship-specific communication manager used to exchange
    ///   messages with the Admiralty.
    ///
    /// # Returns
    ///
    /// A newly initialized Ship instance.
    fn new(channels: ShipChannelManager<T>) -> Self;

    /// Starts the Ship's execution logic.
    ///
    /// This method is responsible for handling incoming messages from the
    /// Admiralty, processing game events, and submitting actions when
    /// appropriate.
    ///
    /// Communication should be performed through the stored
    /// [`ShipChannelManager`] using the [`ShipMessageManager`] interface.
    ///
    /// The implementation should terminate when the game ends or when the
    /// Admiralty disconnects.
    fn run(&mut self);
}
