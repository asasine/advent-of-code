//! Day 4: Perilous Pier
//!
//! https://adventofcode.com/2026/day/4

use itertools::Itertools;
use nom::lib::std;
use std::str::FromStr;
use tracing::instrument;

#[instrument(skip(input), level = "debug")]
fn part1(input: &str) -> usize {
    input
        .lines()
        .flat_map(str::parse::<Barcode>)
        .map(|b| b.min_instructions())
        .sum()
}

#[instrument(skip(input), level = "debug")]
fn part2(input: &str) -> usize {
    input
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<Barcode>()
        .min_instructions()
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl std::fmt::Display for Color {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Color::Red => write!(f, "r"),
            Color::Orange => write!(f, "o"),
            Color::Yellow => write!(f, "y"),
            Color::Green => write!(f, "g"),
            Color::Blue => write!(f, "b"),
            Color::Violet => write!(f, "v"),
        }
    }
}

impl TryFrom<char> for Color {
    type Error = char;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Color::Red),
            'o' => Ok(Color::Orange),
            'y' => Ok(Color::Yellow),
            'g' => Ok(Color::Green),
            'b' => Ok(Color::Blue),
            'v' => Ok(Color::Violet),
            value => Err(value),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
enum InputColor {
    /// An illegible color.
    Any,
    Color(Color),
}

impl TryFrom<char> for InputColor {
    type Error = char;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        if let Ok(color) = value.try_into() {
            Ok(InputColor::Color(color))
        } else if value == '?' {
            Ok(InputColor::Any)
        } else {
            Err(value)
        }
    }
}

impl std::fmt::Display for InputColor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            InputColor::Any => write!(f, "?"),
            InputColor::Color(color) => write!(f, "{}", color),
        }
    }
}

impl InputColor {
    fn color(self) -> Option<Color> {
        match self {
            Self::Any => None,
            Self::Color(color) => Some(color),
        }
    }
}

#[derive(Debug)]
struct Barcode(Vec<InputColor>);

impl FromStr for Barcode {
    type Err = !;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(s.chars().collect())
    }
}

impl FromIterator<char> for Barcode {
    fn from_iter<T: IntoIterator<Item = char>>(iter: T) -> Self {
        Self(iter.into_iter().flat_map(TryFrom::try_from).collect())
    }
}

impl std::fmt::Display for Barcode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for color in &self.0 {
            write!(f, "{}", color)?;
        }

        Ok(())
    }
}

impl Barcode {
    /// The minimum number of instructions to correctly reproduce the barcode when repeated and truncated
    /// to the barcode length.
    ///
    /// [`InputColor::Any`] can be any [`Color`] in the solution.
    fn min_instructions(&self) -> usize {
        // a program P of length k has instruction slots i in 0..k
        // a barcode B of length n has positions b in 0..n
        // an instruction slot i corresponds to a barcode position b=k*r+i for all r
        // a program is valid if the set of B[b] for all r has at most one distinct non-? color
        // each i belongs to exactly one b
        // solution is in bounds 1..=n and has trivial solution of the B replacing ? with r (or any color)
        // first k program length in 1..=n that is valid is the minimum
        let n = self.0.len();
        for k in 1..n {
            // an instruction slot i is valid if the corresponding barcode positions have 0 or 1 valid colors.
            let is_slot_valid = |i: usize| {
                // B[b] for all b=k*r+i for all r
                let barcode_slot_group = self.0.iter().skip(i).step_by(k);

                // ignore ? inputs
                let mut colors = barcode_slot_group.copied().filter_map(InputColor::color);

                // valid if there's 0 or 1 colors
                colors.all_equal()
            };

            // an instruction length is valid if all of its slots are valid
            let valid = (0..k).all(is_slot_valid);
            if valid {
                return k;
            }
        }

        // trivial solution of P=B and replacing all ? with any color
        n
    }
}

fn main() {
    solutions::main_v1(part1, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        let input = include_str!("../../data/examples/2026/04/1.txt");
        assert_eq!(16, part1(input));
    }

    #[test]
    fn part2_example() {
        let input = include_str!("../../data/examples/2026/04/2.txt");
        assert_eq!(16, part2(input));
    }
}
