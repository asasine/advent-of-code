//! Day 10: Icy Expanse
//!
//! https://adventofcode.com/2026/day/10

use core::{cmp::Reverse, fmt::Display, hash::Hash, str::FromStr};
use derive::ParseChar;
use solutions::grid::{Coordinate, Direction, Grid};
use std::collections::{HashMap, HashSet, binary_heap::BinaryHeap, vec_deque::VecDeque};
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
        let mut queue = VecDeque::from([source]);
        let mut dist = HashMap::from([(source, 0usize)]);
        let mut explored = HashSet::new();
        while let Some(v) = queue.pop_front() {
            if let Some(&Cell::Shelter) = self.0.get(v) {
                return dist[&v];
            }

            for w in v.von_neumann().into_iter().flatten().filter(|w| {
                let cell = self.0.get(*w);
                matches!(cell, Some(Cell::Path | Cell::Shelter))
            }) {
                if explored.insert(w) {
                    dist.insert(w, dist[&v] + 1);
                    queue.push_back(w);
                }
            }
        }

        panic!("No path");
    }

    fn find_group_minimum_instructions(&self) -> usize {
        // graph over vertices of all robot positions (tuple), with up to four edges (movement directions)
        #[derive(Debug, Clone, Copy)]
        struct Robot {
            id: usize,
            coordinate: Coordinate,
            instructions_since_start: usize,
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
            cells: Vec<Robot>,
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

        #[derive(Debug, Clone, PartialEq, Eq, Hash)]
        struct Edge {
            source: Vertex,
            direction: Direction,
            target: Vertex,
        }

        fn out_edges(
            grid: &Grid<Cell>,
            source: &Vertex,
            goal: &Vec<(usize, Coordinate)>,
        ) -> impl IntoIterator<Item = Edge> {
            let edges = Direction::ALL.map(|direction| {
                // calculate the next robot state from the source
                let target = source
                    .cells
                    .iter()
                    .zip(goal)
                    .map(|(r, goal)| {
                        let next = r.coordinate.try_move(direction);
                        let next = if let Some(next) = next
                            && let Some(&Cell::Path | &Cell::Shelter | &Cell::Robot) =
                                grid.get(next)
                        {
                            // next is a valid direction for this robot
                            next
                        } else {
                            r.coordinate
                        };

                        let manhattan_to_shelter = next.manhattan(goal.1);

                        Robot {
                            id: r.id,
                            coordinate: next,
                            instructions_since_start: r.instructions_since_start + 1,
                            manhattan_to_shelter,
                        }
                    })
                    .collect();

                Edge {
                    source: source.clone(),
                    direction,
                    target,
                }
            });

            edges.into_iter()
        }

        /// Whether `vertex` is the goal and the search can stop early.
        fn is_goal(grid: &Grid<Cell>, vertex: &Vertex) -> bool {
            vertex
                .cells
                .iter()
                .map(|r| grid.get(r.coordinate))
                .all(|cell| matches!(cell, Some(&Cell::Shelter)))
        }

        struct QueueEntry {
            /// Cost so far + estimated remaining cost
            priority: usize,
            weight: usize,
            vertex: Vertex,
        }

        impl PartialEq for QueueEntry {
            fn eq(&self, other: &Self) -> bool {
                self.priority == other.priority
            }
        }

        impl Eq for QueueEntry {}
        impl Ord for QueueEntry {
            fn cmp(&self, other: &Self) -> std::cmp::Ordering {
                self.priority.cmp(&other.priority)
            }
        }

        impl PartialOrd for QueueEntry {
            fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
                Some(self.cmp(other))
            }
        }

        let goal: Vec<(usize, Coordinate)> = self.find_shelters().collect();
        let source: Vertex = self
            .find_robots()
            .zip(goal.iter())
            .map(|((id, coordinate), goal)| Robot {
                id,
                coordinate,
                instructions_since_start: 0,
                manhattan_to_shelter: coordinate.manhattan(goal.1),
            })
            .collect();

        let mut queue = BinaryHeap::from([Reverse(QueueEntry {
            priority: source.h(),
            weight: 0,
            vertex: source.clone(),
        })]);

        let mut dist = HashMap::from([(source.clone(), 0)]);
        while let Some(Reverse(source)) = queue.pop() {
            if source.weight > dist[&source.vertex] {
                continue;
            }

            if is_goal(&self.0, &source.vertex) {
                return dist[&source.vertex];
            }

            for edge in out_edges(&self.0, &source.vertex, &goal) {
                let best = dist.get(&edge.target).copied().unwrap_or(usize::MAX);
                let weight = dist[&edge.source] + 1;
                if weight < best {
                    // relax edge
                    dist.insert(edge.target.clone(), weight);
                    queue.push(Reverse(QueueEntry {
                        priority: weight + edge.target.h(),
                        weight,
                        vertex: edge.target,
                    }));
                }
            }
        }

        panic!("No path")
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

    fn all_in_shelters(&self, c: impl IntoIterator<Item = Coordinate>) -> bool {
        c.into_iter()
            .all(|c| matches!(self.0.get(c), Some(Cell::Shelter)))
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

fn astar<V, Neighbors>(
    start: V,
    mut out_edges: impl FnMut(&V) -> Neighbors,
    mut h: impl FnMut(&V) -> usize,
    mut is_goal: impl FnMut(&V) -> bool,
) -> Option<usize>
where
    V: Clone + Eq + Hash,
    Neighbors: IntoIterator<Item = (V, usize)>,
{
    todo!()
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
    fn part2_example() {
        setup_tracing();
        let input = include_str!("../../data/examples/2026/10/1.txt");
        assert_eq!(11424, part2(input));
    }
}
