//! Day 6: Obscured Airfield
//!
//! https://adventofcode.com/2026/day/6

use core::{num::ParseIntError, str::FromStr};
use std::collections::{HashMap, HashSet, vec_deque::VecDeque};

use itertools::Itertools;
use tracing::{debug, instrument, trace};

#[instrument(skip(input), level = "debug")]
fn part1(input: &str) -> usize {
    let instruction_manual: InstructionManual = input.parse().unwrap();
    let size = instruction_manual.size();
    let corners = instruction_manual.find_corners();
    debug!(
        size, corners = ?corners
    );

    let distances = corners.map(|u| instruction_manual.bfs(u));
    debug!(?distances);

    let center = distances
        .iter()
        .map(|distances| {
            distances
                .iter()
                .filter_map(
                    |(v, dist)| {
                        if *dist == (size - 1) { Some(*v) } else { None }
                    },
                )
                .collect::<HashSet<_>>()
        })
        .reduce(|acc, next| acc.intersection(&next).copied().collect())
        .unwrap();

    debug!(?center);

    0
}

#[instrument(skip(input), level = "debug")]
fn part2(input: &str) -> usize {
    0
}

fn main() {
    solutions::main(part1, part2);
}

struct InstructionManual(HashMap<usize, HashSet<usize>>);

impl FromStr for InstructionManual {
    type Err = ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut graph: HashMap<usize, HashSet<usize>> = HashMap::new();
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
    fn find_corners(&self) -> [usize; 4] {
        self.0
            .iter()
            .filter_map(|(u, vs)| if vs.len() == 2 { Some(u) } else { None })
            .copied()
            .collect_array()
            .unwrap()
    }

    /// Determine the size of the graph.
    fn size(&self) -> usize {
        self.0.len().isqrt()
    }

    /// Search from `source`, returning a map of distances to every other vertex.
    fn bfs(&self, source: usize) -> HashMap<usize, usize> {
        debug!("DFS from {}", source);
        let mut queue = VecDeque::from([source]);
        let mut explored = HashSet::new();
        let mut parents = HashMap::new();
        let mut distances = HashMap::from([(source, 0)]);
        while let Some(source) = queue.pop_front() {
            if let Some(targets) = self.0.get(&source) {
                for &target in targets {
                    if explored.insert(target) {
                        parents.insert(target, source);
                        distances.insert(target, distances.get(&source).unwrap() + 1);
                        queue.push_back(target);
                    }
                }
            }
        }

        distances
    }
}

#[cfg(test)]
mod tests {
    use solutions::setup_tracing;

    use super::*;

    #[test]
    fn part1_example() {
        setup_tracing();
        let input = include_str!("../../data/examples/2026/06/1.txt");
        assert_eq!(0, part1(input));
    }

    #[test]
    fn part2_example() {
        let input = include_str!("../../data/examples/2026/06/1.txt");
        assert_eq!(0, part2(input));
    }
}
