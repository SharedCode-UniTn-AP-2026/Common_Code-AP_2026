/// This module contains the Admiralty API, which provides an interface for communication between the Admiralty and other components of the system, such as Ships and the Cartographer. It includes the necessary structures and methods to manage channels and facilitate message passing.
pub mod admiralty;
/// This module contains the Cartographer API, which provides an interface for communication between the Cartographer and the Admiralty. It includes the necessary structures and methods to manage channels and facilitate message passing.
pub mod cartographer;
mod channel_manager_generator;
/// This module contains the Ship API, which provides an interface for communication between the Ships and the Admiralty. It includes the necessary structures and methods to manage channels and facilitate message passing.
pub mod ship;

pub use channel_manager_generator::generate_all_channel_managers;
