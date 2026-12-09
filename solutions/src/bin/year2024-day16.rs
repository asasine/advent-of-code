//! Day 16: Reindeer Maze
//!
//! https://adventofcode.com/2024/day/16

use core::fmt;
use std::{collections::HashSet, str::FromStr};

use aoc_graph::{ShortestPathExt, from_edges};
use solutions::grid::{Coordinate, Direction, Grid};
use tracing::instrument;

#[instrument(skip(input), level = "debug")]
fn part1(input: &str) -> usize {
    let maze = Maze::from_str(input).unwrap();
    let end = maze.end();
    from_edges(|node| maze.moves(node))
        .dijkstra(maze.start(), |cost| *cost)
        .map(|visit| visit.expect("maze distance overflow"))
        .find(|visit| visit.vertex.coordinate == end)
        .map_or(usize::MAX, |visit| {
            usize::try_from(visit.distance).expect("maze cost exceeds usize")
        })
}

#[instrument(skip(input), level = "debug")]
fn part2(input: &str) -> usize {
    let maze = Maze::from_str(input).unwrap();
    let end = maze.end();
    from_edges(|node| maze.moves(node))
        .optimal_goals(maze.start(), |cost| *cost, |node| node.coordinate == end)
        .expect("maze distance overflow")
        .map_or(0, |result| {
            result
                .vertices_on_optimal_walks()
                .map(|node| node.coordinate)
                .collect::<HashSet<_>>()
                .len()
        })
}

fn main() {
    solutions::main_v1(part1, part2)
}

enum Cell {
    Start,
    End,
    Wall,
    Open,
}

impl TryFrom<char> for Cell {
    type Error = char;
    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'S' => Ok(Self::Start),
            'E' => Ok(Self::End),
            '#' => Ok(Self::Wall),
            '.' => Ok(Self::Open),
            _ => Err(value),
        }
    }
}

impl fmt::Display for Cell {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Start => write!(f, "S"),
            Self::End => write!(f, "E"),
            Self::Wall => write!(f, "#"),
            Self::Open => write!(f, "."),
        }
    }
}

struct Maze(Grid<Cell>);

impl FromStr for Maze {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let grid = Grid::from_str(s)?;
        Ok(Self(grid))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Node {
    coordinate: Coordinate,
    direction: Direction,
}

impl Maze {
    fn moves(&self, node: &Node) -> impl Iterator<Item = (Node, u64)> + use<'_> {
        let Node {
            coordinate,
            direction,
        } = *node;
        [
            (direction.turn_left(), 1001),
            (direction, 1),
            (direction.turn_right(), 1001),
        ]
        .into_iter()
        .filter_map(move |(direction, cost)| {
            coordinate
                .try_move(direction)
                .filter(|&c| {
                    self.0
                        .get(c)
                        .is_some_and(|cell| !matches!(cell, Cell::Wall))
                })
                .map(|coordinate| {
                    (
                        Node {
                            coordinate,
                            direction,
                        },
                        cost,
                    )
                })
        })
    }
    /// Get the starting node.
    fn start(&self) -> Node {
        self.0
            .enumerate()
            .find_map(|(coordinate, cell)| match cell {
                Cell::Start => Some(Node {
                    coordinate,
                    direction: Direction::Right,
                }),
                _ => None,
            })
            .unwrap()
    }

    /// Get the ending coordinate. This is not a [`Node`] because the direction is not specified for the puzzle.
    fn end(&self) -> Coordinate {
        self.0
            .enumerate()
            .find_map(|(coordinate, cell)| match cell {
                Cell::End => Some(coordinate),
                _ => None,
            })
            .unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example1() {
        let input = include_str!("../../data/examples/2024/16/1.txt");
        assert_eq!(7036, part1(input));
    }

    #[test]
    fn part1_example2() {
        let input = include_str!("../../data/examples/2024/16/2.txt");
        assert_eq!(11048, part1(input));
    }

    #[test]
    fn part2_example1() {
        let input = include_str!("../../data/examples/2024/16/1.txt");
        assert_eq!(45, part2(input));
    }

    #[test]
    fn part2_example2() {
        let input = include_str!("../../data/examples/2024/16/2.txt");
        assert_eq!(64, part2(input));
    }
}
