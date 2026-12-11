//! Day 10: Icy Expanse
//!
//! https://adventofcode.com/2026/day/10

use core::{fmt::Display, hash::Hash, str::FromStr};
use derive::ParseChar;
use solutions::{
    graph::{Graph, OutEdges, astar, bfs},
    grid::{Coordinate, Direction, Grid},
};
use std::rc::Rc;
use tracing::{debug, instrument};

#[instrument(skip(input), level = "debug")]
fn part1(input: &str) -> usize {
    let regions: Regions = input.parse().into_ok();
    debug!("{}", regions);
    regions.find_minimum_instructions()
}

#[instrument(skip(input), level = "debug")]
fn part2(input: &str) -> usize {
    let regions: Regions = input.parse().into_ok();
    debug!("{}", regions);
    regions.find_group_minimum_instructions()
}

fn main() {
    solutions::main(part1, part2);
}

struct Region(Grid<Cell>);

impl Region {
    /// The minimum number of instructions for all [`Cell::Robot`] to move to a [`Cell::Shelter`].
    fn find_minimum_instructions(&self) -> usize {
        // this probably isn't exactly correct since the shortest SUM may involve an individual
        // robot taking a sub-optimal path
        self.find_robots()
            .map(|(_, c)| c)
            .map(|c| self.find_minimum_instructions_for(c))
            .sum()
    }

    fn find_minimum_instructions_for(&self, source: Coordinate) -> usize {
        struct RobotGraph<'a>(&'a Grid<Cell>);

        impl Graph for RobotGraph<'_> {
            type Vertex = Coordinate;
            type Edge = (Coordinate, Coordinate);
        }

        impl OutEdges for RobotGraph<'_> {
            fn out_edges(
                &self,
                source: &Coordinate,
            ) -> impl IntoIterator<Item = (Coordinate, Coordinate)> {
                self.adjacent_vertices(source)
                    .into_iter()
                    .map(|target| (*source, target))
            }

            fn source(&self, edge: &(Coordinate, Coordinate)) -> Coordinate {
                edge.0
            }

            fn target(&self, edge: &(Coordinate, Coordinate)) -> Coordinate {
                edge.1
            }

            fn adjacent_vertices(
                &self,
                source: &Coordinate,
            ) -> impl IntoIterator<Item = Coordinate> {
                source
                    .von_neumann()
                    .into_iter()
                    .flatten()
                    .filter(|&target| {
                        matches!(self.0.get(target), Some(Cell::Path | Cell::Shelter))
                    })
            }
        }

        let mut shelter = None;
        let output = bfs::search(
            source,
            RobotGraph(&self.0),
            bfs::on_vertex_discovered(|&vertex| {
                if matches!(self.0.get(vertex), Some(Cell::Shelter)) {
                    shelter = Some(vertex);
                    true
                } else {
                    false
                }
            }),
        );

        let shelter = shelter.expect("No path");
        output.vertices[&shelter].distance
    }

    fn find_group_minimum_instructions(&self) -> usize {
        // graph over vertices of all robot positions (tuple), with up to four edges (movement directions)
        #[derive(Debug, Clone, Copy)]
        struct Robot {
            id: usize,
            coordinate: Coordinate,
            manhattan_to_shelter: usize,
        }

        impl PartialEq for Robot {
            fn eq(&self, other: &Self) -> bool {
                self.id == other.id && self.coordinate == other.coordinate
            }
        }

        impl Eq for Robot {}

        impl Hash for Robot {
            fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
                self.id.hash(state);
                self.coordinate.hash(state);
            }
        }

        #[derive(Debug, Clone, PartialEq, Eq, Hash)]
        struct Vertex {
            cells: Rc<[Robot]>,
        }

        impl Vertex {
            fn h(&self) -> usize {
                self.cells
                    .iter()
                    .map(|r| r.manhattan_to_shelter)
                    .max()
                    .unwrap_or(0)
            }
        }

        impl FromIterator<Robot> for Vertex {
            fn from_iter<I: IntoIterator<Item = Robot>>(iter: I) -> Self {
                Self {
                    cells: iter.into_iter().collect(),
                }
            }
        }

        struct RobotGraph<'a> {
            grid: &'a Grid<Cell>,
            goal: &'a [(usize, Coordinate)],
        }

        impl Graph for RobotGraph<'_> {
            type Vertex = Vertex;
            type Edge = (Vertex, Vertex);
        }

        impl OutEdges for RobotGraph<'_> {
            fn out_edges(&self, source: &Vertex) -> impl IntoIterator<Item = (Vertex, Vertex)> {
                self.adjacent_vertices(source)
                    .into_iter()
                    .map(|target| (source.clone(), target))
            }

            fn source(&self, edge: &(Vertex, Vertex)) -> Vertex {
                edge.0.clone()
            }

            fn target(&self, edge: &(Vertex, Vertex)) -> Vertex {
                edge.1.clone()
            }

            fn adjacent_vertices(&self, source: &Vertex) -> impl IntoIterator<Item = Vertex> {
                Direction::ALL.into_iter().map(|direction| {
                    source
                        .cells
                        .iter()
                        .zip(self.goal)
                        .map(|(r, goal)| {
                            let next = r.coordinate.try_move(direction);
                            let next = if let Some(next) = next
                                && let Some(&Cell::Path | &Cell::Shelter | &Cell::Robot) =
                                    self.grid.get(next)
                            {
                                next
                            } else {
                                r.coordinate
                            };

                            Robot {
                                id: r.id,
                                coordinate: next,
                                manhattan_to_shelter: next.manhattan(goal.1),
                            }
                        })
                        .collect()
                })
            }
        }

        /// Whether `vertex` is the goal and the search can stop early.
        fn is_goal(grid: &Grid<Cell>, vertex: &Vertex) -> bool {
            vertex
                .cells
                .iter()
                .map(|r| grid.get(r.coordinate))
                .all(|cell| matches!(cell, Some(&Cell::Shelter)))
        }

        let goal: Vec<(usize, Coordinate)> = self.find_shelters().collect();
        let source: Vertex = self
            .find_robots()
            .zip(goal.iter())
            .map(|((id, coordinate), goal)| Robot {
                id,
                coordinate,
                manhattan_to_shelter: coordinate.manhattan(goal.1),
            })
            .collect();

        let mut goal_vertex = None;
        let output = astar::search(
            source,
            RobotGraph {
                grid: &self.0,
                goal: &goal,
            },
            Vertex::h,
            |_| 1,
            astar::on_examine_vertex(|vertex: &Vertex| {
                if is_goal(&self.0, vertex) {
                    goal_vertex = Some(vertex.clone());
                    true
                } else {
                    false
                }
            }),
        );

        let goal_vertex = goal_vertex.expect("No path");
        output.vertices[&goal_vertex].distance
    }

    /// Find all robots, with an identifier for their sort order.
    fn find_robots(&self) -> impl Iterator<Item = (usize, Coordinate)> {
        self.find(Cell::Robot)
    }

    fn find_shelters(&self) -> impl Iterator<Item = (usize, Coordinate)> {
        self.find(Cell::Shelter)
    }

    fn find(&self, matching: Cell) -> impl Iterator<Item = (usize, Coordinate)> {
        self.0
            .enumerate()
            .filter_map(move |(c, &cell)| (cell == matching).then_some(c))
            .enumerate()
    }
}

struct Regions(Vec<Region>);

impl Regions {
    /// The product of all [`Region::find_minimum_instructions`].
    fn find_minimum_instructions(&self) -> usize {
        self.0
            .iter()
            .map(|r| r.find_minimum_instructions())
            .product()
    }

    /// The product of all [`Region::find_group_minimum_instructions`].
    fn find_group_minimum_instructions(&self) -> usize {
        self.0
            .iter()
            .map(|r| r.find_group_minimum_instructions())
            .product()
    }
}

impl FromStr for Regions {
    type Err = !;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let region_sep = if s.contains("\r\n") {
            "\r\n\r\n"
        } else {
            "\n\n"
        };

        let regions = s.split(region_sep).map(str::parse).flatten().collect();
        Ok(Self(regions))
    }
}

impl Display for Regions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (i, region) in self.0.iter().enumerate() {
            writeln!(f, "Region {}\n{}", i, region)?;
        }

        Ok(())
    }
}

impl FromStr for Region {
    type Err = char;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(s.parse()?))
    }
}

impl Display for Region {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

#[derive(ParseChar, Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Cell {
    #[char('.')]
    Path,
    #[char('#')]
    Crystal,
    #[char('@')]
    Robot,
    #[char('S')]
    Shelter,
}

#[cfg(test)]
mod tests {
    use solutions::setup_tracing;

    use super::*;

    #[test]
    fn part1_example() {
        let input = include_str!("../../data/examples/2026/10/1.txt");
        assert_eq!(48384, part1(input));
    }

    #[test]
    fn part1_finds_the_nearest_shelter() {
        assert_eq!(part1("#######\n#S..@S#\n#######"), 1);
    }

    #[test]
    fn part1_follows_paths_around_crystals() {
        assert_eq!(part1("#######\n#@#..S#\n#.....#\n#######"), 6);
    }

    #[test]
    #[should_panic(expected = "No path")]
    fn part1_cannot_move_through_other_robots() {
        part1("#######\n#@@..S#\n#######");
    }

    #[test]
    fn group_minimum_instructions_follows_shortest_path() {
        let region: Region = "######\n#@..S#\n######".parse().unwrap();

        assert_eq!(region.find_group_minimum_instructions(), 3);
    }

    #[test]
    fn group_minimum_instructions_allows_blocked_robots_to_wait() {
        let region: Region = "########\n#@S#@.S#\n########".parse().unwrap();

        assert_eq!(region.find_group_minimum_instructions(), 2);
    }

    #[test]
    #[should_panic(expected = "No path")]
    fn group_minimum_instructions_rejects_unreachable_shelter() {
        let region: Region = "#####\n#@#S#\n#####".parse().unwrap();

        region.find_group_minimum_instructions();
    }

    #[test]
    fn part2_example() {
        setup_tracing();
        let input = include_str!("../../data/examples/2026/10/1.txt");
        assert_eq!(11424, part2(input));
    }
}
