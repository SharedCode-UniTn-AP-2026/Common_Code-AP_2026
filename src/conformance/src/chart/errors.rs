use thiserror::Error;

/// [`GenError::CantPlace`] variants
#[non_exhaustive]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GenErrItem {
    /// Island
    Island,
    /// Cliff
    Cliff,
    /// Rock
    Rock,
    /// Treasure
    Treasure,
}

/// Generator error
#[non_exhaustive]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Error)]
pub enum GenError {
    /// `archipelago_radius` exceeds `i32::MAX / 2`.
    #[error("`archipelago_radius` > `i32::MAX / 2`.")]
    RadiusTooLarge,
    /// `archipelago_radius <= 1`.
    #[error("`archipelago_radius` <= `1`.")]
    RadiusTooSmall,
    /// Fails step 2
    #[error("`archipelago_radius` <= `vision_range`.")]
    VisionRangeTooHigh,
    /// No possible way of placing all the given terrains
    /// Can't pass 3-5 and 7 at the same time
    #[error("There are too many terrains to place everything on this sea.")]
    TooManyTerrains,
    /// Fails steps 3-5 and 7
    #[error("Cannot place `{item:?}`, the sea might be too crowded.")]
    CantPlace {
        /// The item that cannot be placed
        item: GenErrItem,
    },
    /// Fails step 6
    #[error("The water is not connected by clear water alone.")]
    WaterNotConnected,
    /// Fails step 9
    #[error("The Clues do not narrow the sea down to a single cell.")]
    Unsolvable,
}
