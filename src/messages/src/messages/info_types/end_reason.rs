/// # Ship end reason
///
/// Describes why a Ship's participation in the game ended.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum EndReason {
    /// The Ship sank.
    Sunk,
    /// The Ship correctly declared the Treasure's location.
    Declared,
    /// The configured round limit was reached.
    RoundCap,
}
