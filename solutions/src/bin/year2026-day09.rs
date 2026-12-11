//! Day 9: Peaceful Parlor
//!
//! https://adventofcode.com/2026/day/9

use core::{fmt::Display, str::FromStr};
use itertools::Itertools;
use solutions::grid::{Coordinate, Four, Grid};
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
fn part2(input: &str) -> u64 {
    let original: Mainboard = input.parse().unwrap();
    debug!("\n{}", original.0);
    let deduced = original.deduce().complete();
    deduced.print_time()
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

    /// Complete the circuit by filling in all shapes into a single, continuous circuit.
    fn complete(mut self) -> Self {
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
                if cell != Cell::Damaged {
                    return None;
                }

                let neighbors = c.von_neumann().map(|c| c.and_then(|c| self.0.get(c)));

                // determine if each direction allows and/or requires a trace to leave into it
                const MUST_POSSIBILITIES: Four<[Trace; 3]> = Four {
                    up: [Trace::Vertical, Trace::BelowLeft, Trace::BelowRight],
                    right: [Trace::Horizontal, Trace::AboveLeft, Trace::BelowLeft],
                    down: [Trace::Vertical, Trace::AboveLeft, Trace::AboveRight],
                    left: [Trace::Horizontal, Trace::AboveRight, Trace::BelowRight],
                };

                let must = neighbors.zip(MUST_POSSIBILITIES).map(|(cell, possibilities)| {
                    matches!(cell, Some(Cell::Trace(trace)) if possibilities.contains(trace))
                });

                let can = must
                    .zip(neighbors)
                    .map(|(must, cell)| must || cell == Some(&Cell::Damaged));

                trace!(?c, ?cell, ?must, ?can);

                Trace::try_from_must(must)
                    .or(Trace::try_from_can(can))
                    .map(|trace| (c, Cell::Trace(trace)))
                    .ok()
            })
            .collect_vec()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Cell {
    /// `#`
    Obstruction,
    /// `.`
    Damaged,
    Trace(Trace),
}

impl TryFrom<char> for Cell {
    type Error = char;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        use Cell::*;
        Ok(match value {
            '#' => Obstruction,
            '.' => Damaged,
            value => Trace(value.try_into()?),
        })
    }
}

impl Display for Cell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let c: &dyn Display = match self {
            Self::Obstruction => &'#',
            Self::Damaged => &'.',
            Self::Trace(trace) => trace,
        };

        c.fmt(f)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Trace {
    /// `|`
    Vertical,
    /// `-`
    Horizontal,
    /// `F`
    BelowRight,
    /// `7`
    BelowLeft,
    /// `L`
    AboveRight,
    /// `J`
    AboveLeft,
}

impl Trace {
    /// Whether the current trace connects to each cardinal direction.
    fn connects_to(&self) -> Four<bool> {
        use Trace::*;
        Four {
            up: matches!(self, Vertical | BelowLeft | BelowRight),
            right: matches!(self, Horizontal | AboveLeft | BelowLeft),
            down: matches!(self, Vertical | AboveLeft | AboveRight),
            left: matches!(self, Horizontal | AboveRight | AboveLeft),
        }
    }

    fn try_from_must(
        Four {
            up,
            right,
            down,
            left,
        }: Four<bool>,
    ) -> Result<Self, ()> {
        if up && right {
            Ok(Trace::AboveRight)
        } else if right && down {
            Ok(Trace::BelowRight)
        } else if down && left {
            Ok(Trace::BelowLeft)
        } else if left && up {
            Ok(Trace::AboveLeft)
        } else if up && down {
            Ok(Trace::Vertical)
        } else if left && right {
            Ok(Trace::Horizontal)
        } else {
            Err(())
        }
    }

    fn try_from_can(can: Four<bool>) -> Result<Self, ()> {
        match can {
            Four {
                up: true,
                right: true,
                down: false,
                left: false,
            } => Ok(Trace::AboveRight),
            Four {
                up: false,
                right: true,
                down: true,
                left: false,
            } => Ok(Trace::BelowRight),
            Four {
                up: false,
                right: false,
                down: true,
                left: true,
            } => Ok(Trace::BelowLeft),
            Four {
                up: true,
                right: false,
                down: false,
                left: true,
            } => Ok(Trace::AboveLeft),
            Four {
                up: true,
                right: false,
                down: true,
                left: false,
            } => Ok(Trace::Vertical),
            Four {
                up: false,
                right: true,
                down: false,
                left: true,
            } => Ok(Trace::Horizontal),
            _ => Err(()),
        }
    }
}

impl TryFrom<char> for Trace {
    type Error = char;
    fn try_from(value: char) -> Result<Self, Self::Error> {
        use Trace::*;
        match value {
            '|' => Ok(Vertical),
            '-' => Ok(Horizontal),
            'F' => Ok(BelowRight),
            '7' => Ok(BelowLeft),
            'L' => Ok(AboveRight),
            'J' => Ok(AboveLeft),
            value => Err(value),
        }
    }
}

impl Display for Trace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let c = match self {
            Self::Vertical => '|',
            Self::Horizontal => '-',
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
            Self::Damaged => None,
            Self::Trace(Trace::Vertical) => Some(2),
            Self::Trace(Trace::Horizontal) => Some(3),
            Self::Trace(Trace::BelowRight) => Some(5),
            Self::Trace(Trace::BelowLeft) => Some(7),
            Self::Trace(Trace::AboveRight) => Some(11),
            Self::Trace(Trace::AboveLeft) => Some(13),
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
        assert_eq!(662985, part2(input));
        let input = include_str!("../../data/examples/2026/09/3.txt");
        assert_eq!(2663193, part2(input));
    }
}
