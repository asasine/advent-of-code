//! Day 9: Peaceful Parlor
//!
//! https://adventofcode.com/2026/day/9

use core::{fmt::Display, str::FromStr};
use std::{
    collections::{HashMap, HashSet},
    process::Command,
};

use itertools::Itertools;
use solutions::grid::{Coordinate, Grid};
use tracing::{debug, instrument, trace};

#[instrument(skip(input), level = "debug")]
fn part1(input: &str) -> u64 {
    let original: Mainboard = input.parse().unwrap();
    debug!("\n{}", original.0);
    let deduced = original.deduce();
    debug!("\n{}", deduced.0);
    deduced.print_time()
}

#[instrument(skip(input), level = "debug")]
fn part2(input: &str) -> usize {
    0
}

fn main() {
    solutions::main(part1, part2);
}

struct Mainboard(Grid<Cell>);
impl FromStr for Mainboard {
    type Err = !;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(s.parse().unwrap()))
    }
}

impl Mainboard {
    /// Deduce as many shapes as possible from the board.
    fn deduce(mut self) -> Self {
        let mut first = true;
        let mut changed = 0;
        while first || changed > 0 {
            first = false;
            changed = 0;
            let assignments = self
                .deduce_singular_possibilities()
                .into_iter()
                .collect_vec();

            for (c, cell) in assignments {
                trace!("Setting {} to {:?}", c, cell);
                *self.0.get_mut(c).unwrap() = cell;
                changed += 1;
            }

            trace!("Changed {} cells", changed);
            trace!("\n{}\n", self.0);
        }

        self
    }

    fn print_time(&self) -> u64 {
        self.0
            .enumerate()
            .map(|(c, cell)| {
                let base = cell.microseconds_to_print().unwrap_or_default() as u64;
                let position_factor = 1 + c.y as u64 + 1000 * c.x as u64;
                base * position_factor
            })
            .sum()
    }

    /// Deduce the cells that have a singular possibility.
    fn deduce_singular_possibilities(&self) -> impl IntoIterator<Item = (Coordinate, Cell)> {
        // every trace connects in exactly two directions
        // determine the possibilities for every cell, pop cells with only one possibility and assign, propagate new possibilities, loop
        let extent = self.0.extent();
        extent
            .grid_iter()
            .filter_map(|c| {
                let &cell = self.0.get(c).unwrap();
                if cell != Cell::DamagedTrace {
                    return None;
                }

                // can be something else
                let [up, right, down, left] =
                    c.von_neumann().map(|c| c.and_then(|c| self.0.get(c)));

                // determine if each direction allows and/or requires a trace to leave into it
                let must_up = matches!(
                    up,
                    Some(
                        Cell::VerticalTrace
                            | Cell::CornerTrace(CornerTrace::BelowLeft | CornerTrace::BelowRight)
                    )
                );

                let must_right = matches!(
                    right,
                    Some(
                        Cell::HorizontalTrace
                            | Cell::CornerTrace(CornerTrace::AboveLeft | CornerTrace::BelowLeft)
                    )
                );

                let must_down = matches!(
                    down,
                    Some(
                        Cell::VerticalTrace
                            | Cell::CornerTrace(CornerTrace::AboveLeft | CornerTrace::AboveRight)
                    )
                );

                let must_left = matches!(
                    left,
                    Some(
                        Cell::HorizontalTrace
                            | Cell::CornerTrace(CornerTrace::AboveRight | CornerTrace::BelowRight)
                    )
                );

                trace!(?c, ?cell, ?must_up, ?must_right, ?must_down, ?must_left);

                fn possibility(up: bool, right: bool, down: bool, left: bool) -> Option<Cell> {
                    if up && right {
                        Some(Cell::CornerTrace(CornerTrace::AboveRight))
                    } else if right && down {
                        Some(Cell::CornerTrace(CornerTrace::BelowRight))
                    } else if down && left {
                        Some(Cell::CornerTrace(CornerTrace::BelowLeft))
                    } else if left && up {
                        Some(Cell::CornerTrace(CornerTrace::AboveLeft))
                    } else if up && down {
                        Some(Cell::VerticalTrace)
                    } else if left && right {
                        Some(Cell::HorizontalTrace)
                    } else {
                        None
                    }
                }

                if let Some(must) = possibility(must_up, must_right, must_down, must_left) {
                    return Some((c, must));
                }

                let can_up = matches!(
                    up,
                    Some(
                        Cell::DamagedTrace
                            | Cell::VerticalTrace
                            | Cell::CornerTrace(CornerTrace::BelowLeft | CornerTrace::BelowRight)
                    )
                );
                let can_right = matches!(
                    right,
                    Some(
                        Cell::DamagedTrace
                            | Cell::HorizontalTrace
                            | Cell::CornerTrace(CornerTrace::AboveLeft | CornerTrace::BelowLeft)
                    )
                );
                let can_down = matches!(
                    down,
                    Some(
                        Cell::DamagedTrace
                            | Cell::VerticalTrace
                            | Cell::CornerTrace(CornerTrace::AboveLeft | CornerTrace::AboveRight)
                    )
                );
                let can_left = matches!(
                    left,
                    Some(
                        Cell::DamagedTrace
                            | Cell::HorizontalTrace
                            | Cell::CornerTrace(CornerTrace::AboveRight | CornerTrace::BelowRight)
                    )
                );
                trace!(?c, ?cell, ?can_up, ?can_right, ?can_down, ?can_left);

                match [can_up, can_right, can_down, can_left] {
                    [true, true, false, false] => Some(Cell::CornerTrace(CornerTrace::AboveRight)),
                    [false, true, true, false] => Some(Cell::CornerTrace(CornerTrace::BelowRight)),
                    [false, false, true, true] => Some(Cell::CornerTrace(CornerTrace::BelowLeft)),
                    [true, false, false, true] => Some(Cell::CornerTrace(CornerTrace::AboveLeft)),
                    [true, false, true, false] => Some(Cell::VerticalTrace),
                    [false, true, false, true] => Some(Cell::HorizontalTrace),
                    _ => None,
                }
                .map(|cell| (c, cell))
            })
            .collect_vec()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Cell {
    /// `#`
    Obstruction,

    /// `.`
    DamagedTrace,

    /// `|`
    VerticalTrace,

    /// `-`
    HorizontalTrace,

    CornerTrace(CornerTrace),
}

impl TryFrom<char> for Cell {
    type Error = char;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        use Cell::*;
        Ok(match value {
            '#' => Obstruction,
            '.' => DamagedTrace,
            '|' => VerticalTrace,
            '-' => HorizontalTrace,
            value => CornerTrace(value.try_into()?),
        })
    }
}

impl Display for Cell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let c: &dyn Display = match self {
            Self::Obstruction => &'#',
            Self::DamagedTrace => &'.',
            Self::VerticalTrace => &'|',
            Self::HorizontalTrace => &'-',
            Self::CornerTrace(corner_trace) => corner_trace,
        };

        c.fmt(f)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum CornerTrace {
    /// `F`
    BelowRight,
    /// `7`
    BelowLeft,
    /// `L`
    AboveRight,
    /// `J`
    AboveLeft,
}

impl TryFrom<char> for CornerTrace {
    type Error = char;
    fn try_from(value: char) -> Result<Self, Self::Error> {
        use CornerTrace::*;
        match value {
            'F' => Ok(BelowRight),
            '7' => Ok(BelowLeft),
            'L' => Ok(AboveRight),
            'J' => Ok(AboveLeft),
            value => Err(value),
        }
    }
}

impl Display for CornerTrace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let c = match self {
            Self::BelowRight => 'F',
            Self::BelowLeft => '7',
            Self::AboveRight => 'L',
            Self::AboveLeft => 'J',
        };

        c.fmt(f)
    }
}

impl Cell {
    fn microseconds_to_print(&self) -> Option<u8> {
        match self {
            Self::Obstruction => None,
            Self::DamagedTrace => None,
            Self::VerticalTrace => Some(2),
            Self::HorizontalTrace => Some(3),
            Self::CornerTrace(CornerTrace::BelowRight) => Some(5),
            Self::CornerTrace(CornerTrace::BelowLeft) => Some(7),
            Self::CornerTrace(CornerTrace::AboveRight) => Some(11),
            Self::CornerTrace(CornerTrace::AboveLeft) => Some(13),
        }
    }
}

#[cfg(test)]
mod tests {
    use solutions::setup_tracing;

    use super::*;

    #[test]
    fn part1_example() {
        setup_tracing();
        let input = include_str!("../../data/examples/2026/09/1.txt");
        assert_eq!(290521, part1(input));
        let input = include_str!("../../data/examples/2026/09/2.txt");
        assert_eq!(50104, part1(input));
        let input = include_str!("../../data/examples/2026/09/3.txt");
        assert_eq!(1853455, part1(input));
    }

    #[test]
    fn part2_example() {
        let input = include_str!("../../data/examples/2026/09/1.txt");
        assert_eq!(0, part2(input));
    }
}
