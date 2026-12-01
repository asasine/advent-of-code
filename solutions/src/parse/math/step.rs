use nom::{IResult, Parser, character::complete::digit1, combinator::map_res};

use crate::{grid::Step, parse::math::direction};

/// Parse a direction followed by a step count.
pub fn step(input: &str) -> IResult<&str, Step> {
    let (input, direction) = direction(input)?;
    let (input, count) = map_res(digit1, str::parse).parse(input)?;
    Ok((input, Step { direction, count }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::Direction;

    #[test]
    fn parses_direction_and_count() {
        assert_eq!(
            step("R42"),
            Ok((
                "",
                Step {
                    direction: Direction::Right,
                    count: 42,
                }
            ))
        );
    }

    #[test]
    fn leaves_remaining_input() {
        assert_eq!(
            step("U12,"),
            Ok((
                ",",
                Step {
                    direction: Direction::Up,
                    count: 12,
                }
            ))
        );
    }

    #[test]
    fn rejects_missing_or_invalid_count() {
        assert!(step("R").is_err());
        assert!(step("RX").is_err());
        assert!(step("R999999999999999999999999999999999999").is_err());
    }
}
