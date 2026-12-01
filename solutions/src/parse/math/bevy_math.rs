//! Parsing utilities for [`bevy_math`][`::bevy_math`].

use bevy_math::Dir2;
use nom::{Parser, branch::alt, character::complete::one_of, combinator::map};

/// Parse directional symbols and letters into a [`Dir2`].
///
/// The symbols all parse into one of the [`Dir2::CARDINALS`]:
///
/// - `u`, `U`, `^` => [`Dir2::NORTH`]
/// - `d`, `D`, `v` => [`Dir2::SOUTH`]
/// - `l`, `L`, `<` => [`Dir2::WEST`]
/// - `r`, `R`, `>` => [`Dir2::EAST`]
pub fn dir2(input: &str) -> nom::IResult<&str, Dir2> {
    alt((
        map(one_of("uU^"), |_| Dir2::NORTH),
        map(one_of("dDv"), |_| Dir2::SOUTH),
        map(one_of("lL<"), |_| Dir2::WEST),
        map(one_of("rR>"), |_| Dir2::EAST),
    ))
    .parse(input)
}
