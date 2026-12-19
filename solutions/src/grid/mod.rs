//! A [`Grid`] of things, indexable by a [`Coordinate`].

mod coordinate;
mod direction;
mod grid;
mod line;
mod neighborhood;
mod rectangle;
mod step;

pub use coordinate::{Coordinate, TryMoveByError};
pub use direction::Direction;
pub use grid::{EnumerateOver, Grid};
pub use line::Line;
pub use neighborhood::Four;
pub use rectangle::Rectangle;
pub use step::Step;
