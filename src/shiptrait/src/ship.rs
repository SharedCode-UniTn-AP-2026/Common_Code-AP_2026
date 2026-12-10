use geometry::Map;
use messages::harness_prelude::{ShipChannelManager, ShipMessageManager};

pub trait Ship<T: Map + Clone + PartialEq + Send> {
    fn new(channels: ShipChannelManager<T>) -> Self;

    fn run(&mut self);
}
