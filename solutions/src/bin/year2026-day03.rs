//! Day 3: Foggy Forest
//!
//! https://adventofcode.com/2026/day/3

use itertools::Itertools;
use solutions::grid::{Coordinate, Grid};
use std::fmt::Display;
use std::str::FromStr;
use tracing::{debug, instrument, trace};

#[instrument(skip(input), level = "debug")]
fn part1(input: &str) -> usize {
    let forest: Forest = input.parse().unwrap();
    debug!("forest:\n{}", forest);
    forest.count_tree_squares()
}

#[instrument(skip(input), level = "debug")]
fn part2(input: &str) -> usize {
    let forest: Forest = input.parse().unwrap();
    forest.count_tree_rotated_squares()
}

#[derive(Debug)]
struct Forest(Grid<Cell>);

impl FromStr for Forest {
    type Err = char;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(s.parse()?))
    }
}

impl Display for Forest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl Forest {
    /// Count the number of tree squares in the forest.
    fn count_tree_squares(&self) -> usize {
        self.0
            .enumerate()
            .inspect(|(c, _)| trace!(?c))
            .map(|(c, _)| self.tree_squares(c))
            .inspect(|squares| trace!(?squares))
            .sum()
    }

    /// Count the number of rotated tree squares in the forest.
    fn count_tree_rotated_squares(&self) -> usize {
        // v1: check all rotated squares by trying all possible roots and sizes (O(N^4))
        // self.0
        //     .enumerate()
        //     .map(|(c, _)| self.tree_rotated_squares(c))
        //     .sum()

        // v1: iterate pairs of trees
        // each pair makes one side of a square, and the other two can be calculated directly
        self.0
            .enumerate()
            .filter_map(|(c, &cell)| if cell == Cell::Tree { Some(c) } else { None })
            .array_combinations()
            .filter(|[p, q]| q.x > p.x)
            // don't need to check for "is below" because enumerate() is row-major
            .filter_map(|[p, q]| {
                let dx = q.x - p.x;
                let dy = q.y - p.y;
                let r = Coordinate {
                    x: q.x.checked_sub(dy)?,
                    y: q.y.checked_add(dx)?,
                };

                let s = Coordinate {
                    x: p.x.checked_sub(dy)?,
                    y: p.y.checked_add(dx)?,
                };

                if self.0.extent().contains(r) && self.0.extent().contains(s) {
                    Some([p, q, r, s])
                } else {
                    None
                }
            })
            .map(|corners| self.is_tree(corners) as usize)
            .sum()
    }

    /// Determines the number of squares the `coordinate` is the root of.
    ///
    /// A square is four trees that are equal distance apart. The `coordinate` is the root of a square
    /// if it is the top-left corner.
    fn tree_squares(&self, coordinate: Coordinate) -> usize {
        // check all sizes of potential squares to the end of the row
        let remaining_in_row = self.0.extent().width() - coordinate.x;

        // a square of size=1 is just a single cell, which we don't count
        if remaining_in_row < 2 {
            return 0;
        }

        self.all_squares(coordinate)
            .into_iter()
            .map(|corners| self.is_tree(corners) as usize)
            .sum()
    }

    /// Returns an iterator over all squares that are rooted at the given `coordinate`.
    ///
    /// These are just the squares that have the given `coordinate` as their top-left corner. They may
    /// not be "tree squares."
    fn all_squares(&self, coordinate: Coordinate) -> impl IntoIterator<Item = [Coordinate; 4]> {
        (2..=self.0.extent().width() - coordinate.x)
            .map(move |size| coordinate.square(size).corners())
    }

    /// Returns an iterator over all rotated squares that are rooted at the given `coordinate`.
    ///
    /// These are just the squares that have the given `coordinate` as their top-left corner. They may
    /// not be "rotated tree squares."
    fn all_rotated_squares(
        &self,
        coordinate: Coordinate,
    ) -> impl IntoIterator<Item = [Coordinate; 4]> {
        // start from a normal square and generate all of its rotated versions
        self.all_squares(coordinate)
            .into_iter()
            .flat_map(|corners| {
                // rotate clockwise until the top-left corner reaches the top-right
                let original_top_right = corners[1];
                core::iter::successors(Some(corners), move |&[mut tl, mut tr, mut br, mut bl]| {
                    tl.x += 1;
                    tr.y += 1;
                    br.x -= 1;
                    bl.y -= 1;
                    if tl == original_top_right {
                        // this is the same square as the original Some(corners)
                        // emitting it would double-count
                        None
                    } else {
                        Some([tl, tr, br, bl])
                    }
                })
            })
    }

    /// Determines the number of rotated squares the `coordinate` is the root of.
    ///
    /// A rotated square is four trees that all sit an equal distance apart.
    fn tree_rotated_squares(&self, coordinate: Coordinate) -> usize {
        self.all_rotated_squares(coordinate)
            .into_iter()
            .map(|corners| self.is_tree(corners) as usize)
            .sum()
    }

    /// Determines if all the given `coordinates` are trees.
    fn is_tree(&self, coordinates: impl IntoIterator<Item = Coordinate>) -> bool {
        coordinates
            .into_iter()
            .all(|c| self.0.get(c) == Some(&Cell::Tree))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cell {
    Tree,
    Ground,
}

impl TryFrom<char> for Cell {
    type Error = char;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Cell::Tree),
            '.' => Ok(Cell::Ground),
            value => Err(value),
        }
    }
}

impl Display for Cell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Cell::Tree => write!(f, "#"),
            Cell::Ground => write!(f, "."),
        }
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
        assert_eq!(1, part1(include_str!("../../data/examples/2026/03/1.txt")));
        assert_eq!(1, part1(include_str!("../../data/examples/2026/03/2.txt")));
        assert_eq!(1, part1(include_str!("../../data/examples/2026/03/3.txt")));
        assert_eq!(1, part1(include_str!("../../data/examples/2026/03/4.txt")));
        assert_eq!(2, part1(include_str!("../../data/examples/2026/03/5.txt")));
        assert_eq!(2, part1(include_str!("../../data/examples/2026/03/6.txt")));
        assert_eq!(2, part1(include_str!("../../data/examples/2026/03/7.txt")));
        assert_eq!(2, part1(include_str!("../../data/examples/2026/03/8.txt")));
        assert_eq!(5, part1(include_str!("../../data/examples/2026/03/9.txt")));
        assert_eq!(
            30,
            part1(include_str!("../../data/examples/2026/03/10.txt"))
        );
    }

    #[test]
    fn part2_example() {
        assert_eq!(1, part2(include_str!("../../data/examples/2026/03/11.txt")));
        assert_eq!(1, part2(include_str!("../../data/examples/2026/03/12.txt")));
        assert_eq!(1, part2(include_str!("../../data/examples/2026/03/13.txt")));
        assert_eq!(1, part2(include_str!("../../data/examples/2026/03/14.txt")));
        assert_eq!(6, part2(include_str!("../../data/examples/2026/03/15.txt")));
        assert_eq!(6, part2(include_str!("../../data/examples/2026/03/16.txt")));
        assert_eq!(5, part2(include_str!("../../data/examples/2026/03/17.txt")));
        assert_eq!(
            196,
            part2(include_str!("../../data/examples/2026/03/18.txt"))
        );
    }
}
