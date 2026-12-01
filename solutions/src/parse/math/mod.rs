//! Parsing utilities for math primitives, such as [`bevy_math`][`::bevy_math`].

pub mod bevy_math;
mod direction;
mod step;

pub use direction::direction;
pub use step::step;
