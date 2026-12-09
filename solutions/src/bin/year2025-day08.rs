//! Day 8: Playground
//!
//! https://adventofcode.com/2025/day/8

use aoc_graph::DisjointSets;
use core::str::FromStr;
use itertools::Itertools;
use nalgebra::Point3;
use tracing::instrument;

#[instrument(skip(input), level = "debug")]
fn part1(input: &str) -> usize {
    run(input, Until::N(1000)).product
}

#[instrument(skip(input), level = "debug")]
fn part2(input: &str) -> usize {
    let result = run(input, Until::OneCircuit);
    result.last_two[0].0.x as usize * result.last_two[1].0.x as usize
}

fn main() {
    solutions::main_v1(part1, part2);
}

#[derive(Debug)]
enum Until {
    N(usize),
    OneCircuit,
}

struct RunResult {
    /// The product of the sizes of the three largest circuits.
    product: usize,

    /// The last two circuits that were combined.
    last_two: [JunctionBox; 2],
}

#[instrument(skip(input), level = "debug")]
fn run(input: &str, until: Until) -> RunResult {
    let boxes: Boxes = input.parse().unwrap();

    let n = boxes.0.len();
    let mut edges = (0..n)
        .tuple_combinations()
        .map(|(a, b)| {
            let (p, q) = (boxes.0[a].0, boxes.0[b].0);
            (
                a,
                b,
                (p.x - q.x).pow(2) + (p.y - q.y).pow(2) + (p.z - q.z).pow(2),
            )
        })
        .collect_vec();
    edges.sort_unstable_by_key(|&(a, b, distance)| (distance, a, b));

    let limit = match until {
        Until::N(n) => n,
        Until::OneCircuit => edges.len(),
    };
    let mut circuits = DisjointSets::new(0..n);
    let mut last_two = [JunctionBox(Point3::new(0, 0, 0)); 2];
    for edge in circuits.consider_edges(edges.into_iter().take(limit)) {
        let (a, b, _, merged) = edge.expect("box index missing from connectivity set");
        if let Some(merged) = merged {
            last_two = [boxes.0[a], boxes.0[b]];
            if matches!(until, Until::OneCircuit) && merged.components == 1 {
                break;
            }
        }
    }

    let product = circuits
        .component_sizes()
        .sorted_unstable_by(|a, b| b.cmp(a))
        .take(3)
        .product();

    RunResult { product, last_two }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct JunctionBox(Point3<i64>);

impl FromStr for JunctionBox {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let v = s
            .split(',')
            .flat_map(str::parse)
            .collect_array()
            .ok_or(())?;

        let [x, y, z] = v;
        Ok(JunctionBox(Point3::new(x, y, z)))
    }
}

struct Boxes(Vec<JunctionBox>);

impl FromStr for Boxes {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let boxes = s.lines().map(str::parse).try_collect()?;
        Ok(Boxes(boxes))
    }
}

#[cfg(test)]
mod tests {
    use solutions::setup_tracing;

    use super::*;

    #[test]
    fn part1_example() {
        setup_tracing();
        let input = include_str!("../../data/examples/2025/08/1.txt");
        assert_eq!(40, run(input, Until::N(10)).product);
    }

    #[test]
    fn part2_example() {
        let input = include_str!("../../data/examples/2025/08/1.txt");
        assert_eq!(25272, part2(input));
    }
}
