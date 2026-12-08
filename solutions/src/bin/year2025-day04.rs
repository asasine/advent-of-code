//! Day 4: Printing Department
//!
//! https://adventofcode.com/2025/day/4

use core::fmt::Display;

use solutions::grid::{Coordinate, Grid};
use tracing::{instrument, trace};

#[instrument(skip(input), level = "debug")]
fn part1(input: &str) -> usize {
    let grid = input.parse::<Grid<Cell>>().unwrap();
    trace!("parsed grid:\n{}", grid);

    accessible_roles(&grid).count()
}

#[instrument(skip(input), level = "debug")]
fn part2(input: &str) -> usize {
    use aoc_graph::PeelExt;
    let grid = input.parse::<Grid<Cell>>().unwrap();
    trace!("parsed grid:\n{}", grid);
    Paper(&grid).peel(4).map(|round| round.len()).sum()
}

struct Paper<'a>(&'a Grid<Cell>);

impl aoc_graph::Graph for Paper<'_> {
    type Vertex = Coordinate;
}
impl aoc_graph::Vertices for Paper<'_> {
    fn vertices(&self) -> impl Iterator<Item = Coordinate> {
        self.0
            .enumerate()
            .filter_map(|(c, cell)| matches!(cell, Cell::RollOfPaper).then_some(c))
    }
}
impl<'a> aoc_graph::OutEdges for Paper<'a> {
    type Edge<'g>
        = ()
    where
        Self: 'g;
    fn out_edges<'g>(
        &'g self,
        from: &Coordinate,
    ) -> impl Iterator<Item = (Coordinate, ())> + use<'g, 'a> {
        paper_neighbors(self.0, *from).map(|c| (c, ()))
    }
}
impl aoc_graph::Undirected for Paper<'_> {}

fn main() {
    solutions::main_v1(part1, part2);
}

/// Get an iterator over all coordinates of [`Cell::RollOfPaper`] that are accessible.
fn accessible_roles(grid: &Grid<Cell>) -> impl Iterator<Item = Coordinate> + '_ {
    grid.enumerate()
        .filter(|(_, cell)| matches!(cell, Cell::RollOfPaper))
        .filter(move |(coordinate, _)| count_neighborhood_rolls(&grid, coordinate) < 4)
        .inspect(move |(coordinate, _)| {
            trace!(
                ?coordinate,
                rolls_in_neighborhood = %count_neighborhood_rolls(&grid, coordinate),
                "valid coordinate",
            )
        })
        .map(|(coordinate, _)| coordinate)
}

/// Count the number of rolls of paper in the Moore neighborhood of the given coordinate.
fn count_neighborhood_rolls(grid: &Grid<Cell>, coordinate: &Coordinate) -> usize {
    paper_neighbors(grid, *coordinate).count()
}

fn paper_neighbors(
    grid: &Grid<Cell>,
    coordinate: Coordinate,
) -> impl Iterator<Item = Coordinate> + use<'_> {
    coordinate
        .moore()
        .into_iter()
        .flatten()
        .filter(|&neighbor| matches!(grid.get(neighbor), Some(Cell::RollOfPaper)))
}

#[derive(Debug, Clone, Copy)]
enum Cell {
    Empty,
    RollOfPaper,
}

impl Display for Cell {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Cell::Empty => write!(f, "."),
            Cell::RollOfPaper => write!(f, "@"),
        }
    }
}

impl TryFrom<char> for Cell {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '.' => Ok(Cell::Empty),
            '@' => Ok(Cell::RollOfPaper),
            c => Err(format!("invalid cell character: {}", c)),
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
        let input = include_str!("../../data/examples/2025/04/1.txt");
        assert_eq!(13, part1(input));
    }

    #[test]
    fn part2_example() {
        let input = include_str!("../../data/examples/2025/04/1.txt");
        assert_eq!(43, part2(input));
    }
}
