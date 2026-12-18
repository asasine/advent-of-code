//! Day 10: Icy Expanse
//!
//! https://adventofcode.com/2026/day/10

use core::{fmt::Display, str::FromStr};
use derive::ParseChar;
use graph::{Graph, OutEdges, astar, bfs};
use itertools::Itertools;
use solutions::{
    grid::{Coordinate, Four, Grid},
    iter::IteratorExt,
    num::mixed_radix::{self, MixedRadix},
};
use std::collections::HashMap;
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

struct MazeGraph<'a> {
    grid: &'a Grid<Cell>,
    allow_robots: bool,
}

impl Graph for MazeGraph<'_> {
    type Vertex = Coordinate;
    type Edge = (Coordinate, Coordinate);
}

impl OutEdges for MazeGraph<'_> {
    fn out_edges(&self, source: &Coordinate) -> impl IntoIterator<Item = (Coordinate, Coordinate)> {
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

    fn adjacent_vertices(&self, source: &Coordinate) -> impl IntoIterator<Item = Coordinate> {
        source
            .von_neumann()
            .into_iter()
            .flatten()
            .filter(|&target| match self.grid.get(target) {
                Some(Cell::Path | Cell::Shelter) => true,
                Some(Cell::Robot) => self.allow_robots,
                _ => false,
            })
    }
}

/// Precomputed movement and shelter distance for one cell in a robot's maze.
struct RobotCell {
    /// Local destination indices; blocked directions lead back to this cell.
    ///
    /// Index into [`RobotMaze::cells`].
    next: Four<usize>,
    distance_to_shelter: usize,
}

/// Reachable cells for one robot, addressed by local indices.
struct RobotMaze {
    cells: Vec<RobotCell>,
}

/// A compact graph vertex representing one local cell index per robot.
///
/// The underlying integer identifies all robots' positions simultaneously.
/// When used with [`RobotPositionSpace`], multiple indices are returned, each of
/// which can index one [`RobotMaze::cells`]. The graph stores `&[RobotMaze]`,
/// and so one value can index all of the robots' positions.
///
/// A graph edge applies one shared direction to all robots and encodes their
/// resulting positions, which may have a very different integer value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct RobotPositions(mixed_radix::Value);

/// Packs and unpacks joint robot positions without allocating per vertex.
///
/// Each robot contributes one digit, in maze order. Its radix is the number of
/// cells reachable from its shelter, found by BFS before the joint search.
///
/// For two robots with 100 and 50 cells, the value is `a + 100 * b`. Values 0-99
/// cover robot 0's positions while robot 1 stays at index 0; values 100-199 do
/// the same with robot 1 at index 1. Value 307 represents positions `(7, 3)`,
/// not a sequence of 307 movements.
///
/// Capacity is the product of the cell counts and must fit in [`usize`], checked
/// at construction. Shared movement may leave many of these arrangements
/// unreachable; A* only stores the ones it encounters.
///
/// Decoding yields one [`RobotMaze::cells`] index per robot in [`RobotGraph::mazes`].
/// [`RobotGraph`] borrows this position space and the slice of [`RobotMaze`], then
/// zips the decoded indices with the mazes. Each index then selects one [`RobotCell`]
/// from [`RobotMaze::cells`], which provides the precomputed next destinations and
/// the current distance to its isolated shelter.
struct RobotPositionSpace(MixedRadix);

impl RobotPositionSpace {
    /// Uses each maze's cell count as the radix for that robot's position.
    fn new(mazes: &[RobotMaze]) -> Self {
        Self(MixedRadix::new(mazes.iter().map(|maze| maze.cells.len())))
    }

    /// Packs one local cell index per robot, in maze order.
    fn positions(&self, indices: impl IntoIterator<Item = usize>) -> RobotPositions {
        RobotPositions(self.0.encode(indices))
    }

    /// Packs the four movement destinations together, consuming each robot once.
    fn neighbors(&self, indices: impl IntoIterator<Item = Four<usize>>) -> Four<RobotPositions> {
        self.0
            .encode_many(indices.into_iter().map(Four::into_clockwise))
            .map(RobotPositions)
            .into()
    }

    /// Yields local cell indices in the same maze order.
    fn indices(&self, positions: RobotPositions) -> impl Iterator<Item = usize> + '_ {
        self.0.decode(positions.0)
    }
}

/// Implicit graph whose edges apply one shared movement instruction to every robot.
///
/// Maze tables and the position space are borrowed rather than stored in each vertex.
#[derive(Clone, Copy)]
struct RobotGraph<'a> {
    /// Each robot and its reachable cells.
    mazes: &'a [RobotMaze],
    position_space: &'a RobotPositionSpace,
}

impl RobotGraph<'_> {
    /// Shared movement needs at least as many steps as the slowest robot does alone.
    fn h(&self, vertex: RobotPositions) -> usize {
        self.cells(vertex)
            .map(|cell| cell.distance_to_shelter)
            .max()
            .unwrap_or(0)
    }

    /// Get the cells for each robot indicated in `positions`.
    fn cells(&self, positions: RobotPositions) -> impl Iterator<Item = &RobotCell> {
        self.mazes
            .iter()
            .zip(self.position_space.indices(positions))
            .map(|(maze, index)| maze.cells.get(index).unwrap())
    }
}

impl Graph for RobotGraph<'_> {
    type Vertex = RobotPositions;
    type Edge = (RobotPositions, RobotPositions);
}

impl OutEdges for RobotGraph<'_> {
    fn out_edges(&self, source: &Self::Vertex) -> impl IntoIterator<Item = Self::Edge> {
        self.adjacent_vertices(source)
            .into_iter()
            .map(|target| (*source, target))
    }

    fn source(&self, edge: &Self::Edge) -> Self::Vertex {
        edge.0
    }

    fn target(&self, edge: &Self::Edge) -> Self::Vertex {
        edge.1
    }

    fn adjacent_vertices(&self, source: &Self::Vertex) -> impl IntoIterator<Item = Self::Vertex> {
        self.position_space
            .neighbors(self.cells(*source).map(|cell| cell.next))
    }
}

impl Region {
    /// The minimum number of instructions for all [`Cell::Robot`] to move to a [`Cell::Shelter`].
    fn find_minimum_instructions(&self) -> usize {
        // this probably isn't exactly correct since the shortest SUM may involve an individual
        // robot taking a sub-optimal path
        self.find_robots()
            .pluck1()
            .map(|c| self.find_minimum_instructions_for(c))
            .sum()
    }

    fn find_minimum_instructions_for(&self, source: Coordinate) -> usize {
        let mut shelter = None;
        let output = bfs::search(
            source,
            MazeGraph {
                grid: &self.0,
                allow_robots: false,
            },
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

    /// Shortest maze distances to a shelter, ignoring synchronized movement.
    fn distances_to_shelter(&self, shelter: Coordinate) -> HashMap<Coordinate, usize> {
        bfs::search(
            shelter,
            MazeGraph {
                grid: &self.0,
                allow_robots: true,
            },
            (),
        )
        .vertices
        .into_iter()
        .map(|(coordinate, properties)| (coordinate, properties.distance))
        .collect()
    }

    /// Uses A* over joint robot positions, guided by precomputed maze distances.
    fn find_group_minimum_instructions(&self) -> usize {
        // Each robot and its row-order-paired shelter occupy an isolated maze.
        let (mazes, source, goal): (Vec<_>, Vec<_>, Vec<_>) = self
            .find_robots()
            .pluck1()
            .zip(self.find_shelters().pluck1())
            .map(|(robot, shelter)| {
                let distances = self.distances_to_shelter(shelter);
                let coordinates: Vec<_> = distances.keys().copied().collect();
                let indices: HashMap<_, _> =
                    coordinates.iter().copied().enumerate().flip().collect();

                let cells = coordinates
                    .into_iter()
                    .enumerate()
                    .map(|(index, coordinate)| RobotCell {
                        next: Four::from_fn(|direction| {
                            coordinate
                                .try_move(direction)
                                .and_then(|next| indices.get(&next).copied())
                                .unwrap_or(index)
                        }),
                        distance_to_shelter: distances[&coordinate],
                    })
                    .collect();

                let source = *indices.get(&robot).expect("No path");
                let goal = indices[&shelter];
                (RobotMaze { cells }, source, goal)
            })
            .multiunzip();

        let position_space = RobotPositionSpace::new(&mazes);
        let source = position_space.positions(source);
        let goal = position_space.positions(goal);
        let graph = RobotGraph {
            mazes: &mazes,
            position_space: &position_space,
        };
        let output = astar::search(
            source,
            graph,
            |&vertex| graph.h(vertex),
            |_| 1,
            astar::on_examine_vertex(|&vertex| vertex == goal),
        );

        output.vertices.get(&goal).expect("No path").distance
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
    type Err = ParseCellError;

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
    #[pattern('.')]
    Path,
    #[pattern('#')]
    Crystal,
    #[pattern('@')]
    Robot,
    #[pattern('S')]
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
    fn robot_graph_encodes_joint_moves_and_heuristics() {
        let mazes = [
            RobotMaze {
                cells: [(1, [0, 1, 0, 0]), (0, [1, 1, 1, 0])]
                    .map(|(distance_to_shelter, next)| RobotCell {
                        next: next.into(),
                        distance_to_shelter,
                    })
                    .into(),
            },
            RobotMaze {
                cells: [(2, [0, 0, 1, 0]), (1, [0, 1, 2, 1]), (0, [1, 2, 2, 2])]
                    .map(|(distance_to_shelter, next)| RobotCell {
                        next: next.into(),
                        distance_to_shelter,
                    })
                    .into(),
            },
        ];
        let position_space = RobotPositionSpace::new(&mazes);
        let graph = RobotGraph {
            mazes: &mazes,
            position_space: &position_space,
        };

        for (positions, neighbors, heuristic) in [
            ([0, 0], [[0, 0], [1, 0], [0, 1], [0, 0]], 2),
            ([1, 0], [[1, 0], [1, 0], [1, 1], [0, 0]], 2),
            ([0, 1], [[0, 0], [1, 1], [0, 2], [0, 1]], 1),
            ([1, 1], [[1, 0], [1, 1], [1, 2], [0, 1]], 1),
            ([0, 2], [[0, 1], [1, 2], [0, 2], [0, 2]], 1),
            ([1, 2], [[1, 1], [1, 2], [1, 2], [0, 2]], 0),
        ] {
            let vertex = position_space.positions(positions);
            assert_eq!(
                graph
                    .adjacent_vertices(&vertex)
                    .into_iter()
                    .collect::<Vec<_>>(),
                neighbors.map(|positions| position_space.positions(positions)),
                "Neighbors of robot positions {positions:?}"
            );
            assert_eq!(
                graph.h(vertex),
                heuristic,
                "Heuristic of robot positions {positions:?}"
            );
        }
    }

    #[test]
    #[should_panic(expected = "Mixed-radix capacity overflow")]
    fn group_minimum_instructions_rejects_encoding_overflow() {
        let count = usize::BITS as usize;
        let border = "#".repeat(4 * count + 1);
        let region: Region = format!("{border}\n#{}\n{border}", "@.S#".repeat(count))
            .parse()
            .unwrap();

        region.find_group_minimum_instructions();
    }

    #[test]
    fn shelter_distances_follow_maze_and_exclude_disconnected_cells() {
        let region: Region = "#########\n#@#..S#.#\n#.....#.#\n#########"
            .parse()
            .unwrap();
        let shelter = Coordinate { x: 5, y: 1 };
        let distances = region.distances_to_shelter(shelter);

        assert_eq!(distances[&shelter], 0);
        assert_eq!(distances[&Coordinate { x: 1, y: 1 }], 6);
        assert!(!distances.contains_key(&Coordinate { x: 7, y: 1 }));
        assert_eq!(region.find_group_minimum_instructions(), 6);
    }

    #[test]
    fn shelter_distances_can_pass_through_robot_cells() {
        let region: Region = "#######\n#@@..S#\n#######".parse().unwrap();
        let distances = region.distances_to_shelter(Coordinate { x: 5, y: 1 });

        assert_eq!(distances[&Coordinate { x: 1, y: 1 }], 4);
        assert_eq!(distances[&Coordinate { x: 2, y: 1 }], 3);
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
