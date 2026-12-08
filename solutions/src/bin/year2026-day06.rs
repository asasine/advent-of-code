//! Day 6: Obscured Airfield
//!
//! https://adventofcode.com/2026/day/6

use bevy_math::{IVec2, UVec2, Vec2Swizzles};
use core::{
    fmt::Display,
    num::ParseIntError,
    ops::{Add, Sub},
    str::FromStr,
};
use itertools::Itertools;
use solutions::Solution;
use std::collections::{HashMap, HashSet, vec_deque::VecDeque};
use tracing::{debug, info, instrument};

#[allow(refining_impl_trait)]
impl Solution for InstructionManual {
    #[instrument(skip(self), level = "debug")]
    fn part1(&mut self) -> Id {
        let size = self.size();
        let corners = self.find_corners();
        debug!(
            ?size, corners = ?corners
        );

        let distances = corners.map(|u| self.bfs(u));
        debug!(?distances);

        let center = distances
            .iter()
            .map(|distances| {
                distances
                    .iter()
                    .filter_map(|(&v, &dist)| {
                        if dist == (size - Distance(1)) {
                            Some(v)
                        } else {
                            None
                        }
                    })
                    .collect::<HashSet<_>>()
            })
            .reduce(|acc, next| &acc & &next)
            .unwrap();

        info!(?center);

        center.into_iter().exactly_one().unwrap()
    }

    #[instrument(skip(self), level = "debug")]
    fn part2(&mut self) -> UVec2 {
        let known = [
            (Id(1), UVec2 { x: 47, y: 30 }),
            (Id(2), UVec2 { x: 29, y: 59 }),
            (Id(3), UVec2 { x: 56, y: 35 }),
        ];

        self.find_absolute(Id(2026), &known).unwrap()
    }
}

fn main() {
    solutions::run::<InstructionManual>()
}

struct InstructionManual(HashMap<Id, HashSet<Id>>);

impl FromStr for InstructionManual {
    type Err = ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut graph: HashMap<Id, HashSet<Id>> = HashMap::new();
        for line in s.lines() {
            let (u, vs) = line.split_once('-').unwrap();
            let u = u.parse()?;
            for v in vs.split(',') {
                let v = v.parse()?;
                graph.entry(u).or_default().insert(v);
                graph.entry(v).or_default().insert(u);
            }
        }

        Ok(Self(graph))
    }
}

impl InstructionManual {
    /// Find the corners of the graph.
    ///
    /// The corners are the four vertices that have a degree of 2.
    ///
    /// # Panics
    /// Panics if there are more than four corners.
    fn find_corners(&self) -> [Id; 4] {
        self.0
            .iter()
            .filter_map(|(u, vs)| if vs.len() == 2 { Some(u) } else { None })
            .copied()
            .collect_array()
            .unwrap()
    }

    /// Determine the size of the graph.
    fn size(&self) -> Distance {
        Distance(self.0.len().isqrt())
    }

    /// Search from `source`, returning a map of distances to every other vertex.
    fn bfs(&self, source: Id) -> HashMap<Id, Distance> {
        debug!("DFS from {:?}", source);
        let mut queue = VecDeque::from([source]);
        let mut explored = HashSet::from([source]);
        let mut parents = HashMap::new();
        let mut distances = HashMap::from([(source, Default::default())]);
        while let Some(source) = queue.pop_front() {
            if let Some(targets) = self.0.get(&source) {
                for &target in targets {
                    if explored.insert(target) {
                        parents.insert(target, source);
                        distances.insert(target, *distances.get(&source).unwrap() + Distance(1));
                        queue.push_back(target);
                    }
                }
            }
        }

        distances
    }

    /// Recover the grid's orientation and translation from three noncollinear anchors.
    fn find_absolute(&self, target: Id, known: &[(Id, UVec2); 3]) -> Option<UVec2> {
        let mut corners = self.find_corners();
        corners.sort_by_key(|id| id.0);
        let distances = corners.map(|u| (u, self.bfs(u)));

        let l = Distance(self.size().0 - 1);
        let [a, rest @ ..] = &distances;
        let b = rest.iter().find(|b| b.1[&a.0] == l).unwrap();
        debug!(a = ?a.0, b = ?b.0);

        let relative = |id| {
            let a = a.1[&id].0 as i32;
            let b = b.1[&id].0 as i32;
            let l = l.0 as i32;
            IVec2 {
                x: (l + a - b) / 2,
                y: (a + b - l) / 2,
            }
        };

        let temporary = known.map(|(id, _)| relative(id));
        let required = known.map(|(_, position)| position.as_ivec2());

        for swap in [false, true] {
            for x_sign in [-1, 1] {
                for y_sign in [-1, 1] {
                    let orient = |position: IVec2| {
                        let position = if swap { position.yx() } else { position };
                        position * IVec2::new(x_sign, y_sign)
                    };

                    let offset = required[0] - orient(temporary[0]);
                    if temporary
                        .iter()
                        .zip(&required)
                        .all(|(&temporary, &required)| orient(temporary) + offset == required)
                    {
                        let absolute = orient(relative(target)) + offset;
                        return Some(absolute.as_uvec2());
                    }
                }
            }
        }

        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Id(usize);
impl FromStr for Id {
    type Err = ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse().map(Self)
    }
}

impl Display for Id {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Distance(usize);

impl Add for Distance {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self(self.0.add(rhs.0))
    }
}

impl Sub for Distance {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self(self.0.saturating_sub(rhs.0))
    }
}
#[cfg(test)]
mod tests {
    use solutions::setup_tracing;

    use super::*;

    #[test]
    fn part1_example() {
        let input = include_str!("../../data/examples/2026/06/1.txt");
        let mut instruction_manual: InstructionManual = input.parse().unwrap();
        assert_eq!(Id(6), instruction_manual.part1());
    }

    #[test]
    fn part2_example() {
        setup_tracing();
        let input = include_str!("../../data/examples/2026/06/1.txt");
        let mut instruction_manual: InstructionManual = input.parse().unwrap();
        instruction_manual.part1();
        assert_eq!(
            Some(UVec2 { x: 12, y: 22 }),
            instruction_manual.find_absolute(
                Id(7),
                &[
                    (Id(1), UVec2 { x: 11, y: 20 }),
                    (Id(2), UVec2 { x: 10, y: 22 }),
                    (Id(3), UVec2 { x: 12, y: 20 })
                ]
            )
        );
    }
}
