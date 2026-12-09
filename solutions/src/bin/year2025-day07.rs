//! Day 7: Laboratories
//!
//! https://adventofcode.com/2025/day/7

use std::collections::{HashMap, HashSet};
use std::{convert::Infallible, ops::ControlFlow};

use aoc_graph::{DfsExt, DfsObservation, PathCountExt, from_edges};
use solutions::grid::{Coordinate, Direction, Grid};
use tracing::instrument;

#[instrument(skip(input), level = "debug")]
fn part1(input: &str) -> usize {
    let grid: Grid<Cell> = input.parse().unwrap();
    let starting_point = grid
        .enumerate()
        .find(|(_, c)| **c == Cell::Start)
        .unwrap()
        .0;

    let mut splitters = HashSet::new();
    let graph = from_edges(|&c| transitions(&grid, c));
    let _ = graph.dfs_run_with(starting_point, |event| {
        if let DfsObservation::ExamineEdge {
            edge: Some(splitter),
            ..
        } = event
        {
            splitters.insert(*splitter);
        }
        ControlFlow::<Infallible>::Continue(())
    });

    splitters.len()
}

#[instrument(skip(input), level = "debug")]
fn part2(input: &str) -> usize {
    let grid: Grid<Cell> = input.parse().unwrap();
    let starting_point = grid
        .enumerate()
        .find(|(_, c)| **c == Cell::Start)
        .unwrap()
        .0;

    let graph = from_edges(|&c| transitions(&grid, c));
    graph
        .count_dag_paths(starting_point, &mut HashMap::new(), |c| {
            grid.get(c.try_move(Direction::Down).unwrap())
                .is_none()
                .then_some(1)
        })
        .expect("beam path count failed")
}

fn main() {
    solutions::main_v1(part1, part2);
}

fn transitions(
    grid: &Grid<Cell>,
    start: Coordinate,
) -> impl Iterator<Item = (Coordinate, Option<Coordinate>)> + use<> {
    let next = start.try_move(Direction::Down).unwrap();
    match grid.get(next) {
        Some(Cell::Splitter) => [Direction::Left, Direction::Right]
            .map(|dir| Some((next.try_move(dir).unwrap(), Some(next)))),
        Some(Cell::Empty) => [Some((next, None)), None],
        None => [None, None],
        other => panic!("unexpected cell: {other:?}"),
    }
    .into_iter()
    .flatten()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cell {
    Empty,
    Start,
    Splitter,
}

impl TryFrom<char> for Cell {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '.' => Ok(Self::Empty),
            'S' => Ok(Self::Start),
            '^' => Ok(Self::Splitter),
            _ => Err(()),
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
        let input = include_str!("../../data/examples/2025/07/1.txt");
        assert_eq!(21, part1(input));
    }

    #[test]
    fn part2_example() {
        let input = include_str!("../../data/examples/2025/07/1.txt");
        assert_eq!(40, part2(input));
    }
}
