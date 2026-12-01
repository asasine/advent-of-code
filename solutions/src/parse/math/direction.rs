use crate::grid::Direction;
use nom::{IResult, Parser, branch::alt, character::complete::one_of};

/// Parse a character into a [`Direction`].
pub fn direction(input: &str) -> IResult<&str, Direction> {
    alt((
        one_of("uU^").map(|_| Direction::Up),
        one_of("dDv").map(|_| Direction::Down),
        one_of("lL<").map(|_| Direction::Left),
        one_of("rR>").map(|_| Direction::Right),
    ))
    .parse(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses() {
        for (input, expected) in [
            ("U", Direction::Up),
            ("u", Direction::Up),
            ("^", Direction::Up),
            ("D", Direction::Down),
            ("d", Direction::Down),
            ("v", Direction::Down),
            ("L", Direction::Left),
            ("l", Direction::Left),
            ("<", Direction::Left),
            ("R", Direction::Right),
            ("r", Direction::Right),
            (">", Direction::Right),
        ] {
            assert_eq!(direction(input), Ok(("", expected)));
        }
    }

    #[test]
    fn leaves_remaining_input() {
        assert_eq!(direction("U123"), Ok(("123", Direction::Up)));
    }

    #[test]
    fn rejects_invalid_input() {
        assert!(direction("X").is_err());
        assert!(direction("").is_err());
    }
}
