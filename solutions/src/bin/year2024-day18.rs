//! Day 18: RAM Run
//!
//! https://adventofcode.com/2024/day/18

use core::fmt;
use std::{collections::HashSet, str::FromStr};

use aoc_graph::{BfsExt, bfs_to, from_neighbors};
use solutions::grid::{Coordinate, Grid};
use tracing::{instrument, trace};

#[instrument(skip(input), level = "debug")]
fn part1(input: &str) -> u64 {
    part1_impl::<71>(input, 1024)
}

fn part1_impl<const SIZE: usize>(input: &str, steps: usize) -> u64 {
    let mut memory_space: MemorySpace<SIZE> = input.parse().unwrap();
    trace!("{}", memory_space);

    memory_space.simulate(steps);
    trace!("{}", memory_space);

    let start = Coordinate { x: 0, y: 0 };
    let end = Coordinate {
        x: SIZE - 1,
        y: SIZE - 1,
    };
    from_neighbors(|&coordinate| memory_space.adjacencies(coordinate))
        .bfs(start)
        .find(|visit| visit.vertex == end)
        .expect("Should have found a path to the target")
        .depth as u64
}

#[instrument(skip(input), level = "debug")]
fn part2(input: &str) -> String {
    part2_impl::<71>(input)
}

fn part2_impl<const SIZE: usize>(input: &str) -> String {
    let memory_space: MemorySpace<SIZE> = input.parse().unwrap();
    let start = Coordinate { x: 0, y: 0 };
    let end = Coordinate {
        x: SIZE - 1,
        y: SIZE - 1,
    };

    let blocking_byte = memory_space.first_blocking_falling_byte(start, end);
    format!("{},{}", blocking_byte.x, blocking_byte.y)
}

fn main() {
    solutions::main_v1(part1, part2)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cell {
    Safe,
    Corrupted,
}

impl fmt::Display for Cell {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Cell::Safe => write!(f, "."),
            Cell::Corrupted => write!(f, "#"),
        }
    }
}

#[derive(Debug, Clone)]
struct MemorySpace<const SIZE: usize> {
    grid: Grid<Cell>,
    falling_bytes: Vec<Coordinate>,
    time: usize,
}

impl<const SIZE: usize> MemorySpace<SIZE> {
    /// Create a new memory space with the given falling bytes.
    ///
    /// The grid is initialized with all safe cells.
    fn new(falling_bytes: Vec<Coordinate>) -> Self {
        let grid = Grid::new(vec![vec![Cell::Safe; SIZE]; SIZE]);
        Self {
            grid,
            falling_bytes,
            time: 0,
        }
    }

    /// Simulate the falling bytes for the given number of steps.
    fn simulate(&mut self, steps: usize) {
        for &byte in self.falling_bytes.iter().skip(self.time).take(steps) {
            *self.grid.get_mut(byte).unwrap() = Cell::Corrupted;
        }

        self.time += steps;
    }

    /// Return an iterator over the adjacencies of the given coordinate.
    fn adjacencies(&self, coordinate: Coordinate) -> impl Iterator<Item = Coordinate> + '_ {
        coordinate
            .von_neumann()
            .into_iter()
            .filter_map(|c| c.filter(|&c| matches!(self.grid.get(c), Some(Cell::Safe))))
    }

    fn path(&self, start: Coordinate, end: Coordinate) -> Option<HashSet<Coordinate>> {
        let graph = from_neighbors(|&coordinate| self.adjacencies(coordinate));
        let (_, parents) = bfs_to(&graph, start, |&c| c == end, |_| ())?;
        Some(parents.vertices_to_root(&end).copied().collect())
    }

    /// Determines the first coordinate in [`Self::falling_bytes`] that prevents a path from `start` to `end`.
    fn first_blocking_falling_byte(&self, start: Coordinate, end: Coordinate) -> Coordinate {
        assert_eq!(self.time, 0, "Should not have simulated any bytes yet");
        let mut memory_space = self.clone();
        let mut path = memory_space
            .path(start, end)
            .expect("End coordinate is not reachable on the initial grid");

        for coordinate in &self.falling_bytes {
            memory_space.simulate(1);
            trace!("Simulated {}ns with {}", memory_space.time, coordinate);
            if path.contains(coordinate) {
                // the current best path was blocked by the falling byte, so we need to recompute
                trace!("Recomputing path after falling byte at {}", coordinate);
                let Some(next) = memory_space.path(start, end) else {
                    trace!("Found a blocking byte at {}", coordinate);
                    return *coordinate;
                };
                path = next;
            }
        }

        unreachable!("Should have found a blocking byte");
    }
}

impl<const SIZE: usize> FromStr for MemorySpace<SIZE> {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let falling_bytes = s
            .lines()
            .map(|l| {
                let mut parts = l.split(',');
                let x = parts
                    .next()
                    .expect("Should have been an x")
                    .parse()
                    .expect("x should have been an integer");

                let y = parts
                    .next()
                    .expect("Should have been a y")
                    .parse()
                    .expect("y should have been an integer");

                Coordinate { x, y }
            })
            .collect();

        Ok(Self::new(falling_bytes))
    }
}

impl<const SIZE: usize> fmt::Display for MemorySpace<SIZE> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Grid at {}ns:", self.time)?;
        writeln!(f, "{}", self.grid)?;
        writeln!(f, "Remaining bytes to fall, in order:")?;
        for fb in self.falling_bytes.iter().skip(self.time) {
            writeln!(f, "{}", fb)?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn part1_example() {
        let input = include_str!("../../data/examples/2024/18/1.txt");
        assert_eq!(22, part1_impl::<7>(input, 12));
    }

    #[test]
    fn part2_example() {
        let input = include_str!("../../data/examples/2024/18/1.txt");
        assert_eq!("6,1", part2_impl::<7>(input));
    }

    #[test]
    fn adjacencies() {
        let input = include_str!("../../data/examples/2024/18/1.txt");
        let mut memory_space: MemorySpace<7> = input.parse().unwrap();
        memory_space.simulate(12);
        let actual = memory_space
            .adjacencies(Coordinate { x: 3, y: 1 })
            .collect::<HashSet<_>>();

        let expected = HashSet::from_iter([Coordinate { x: 3, y: 2 }, Coordinate { x: 4, y: 1 }]);
        assert_eq!(expected, actual);
    }
}
