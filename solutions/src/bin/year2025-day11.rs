//! Day 11: Reactor
//!
//! https://adventofcode.com/2025/day/11

use aoc_graph::{DagError, DagExt, PathCountExt, from_neighbors};
use core::{fmt::Display, hash::Hash, str::FromStr};
use itertools::Itertools;
use std::{collections::HashMap, convert::Infallible};
use tracing::instrument;

#[instrument(skip(input), level = "debug")]
fn part1(input: &str) -> usize {
    let lines: Lines = input.parse().unwrap();
    lines.count_paths(Id::YOU, Id::OUT)
}

#[instrument(skip(input), level = "debug")]
fn part2(input: &str) -> usize {
    let lines: Lines = input.parse().unwrap();
    lines.count_paths_that_visit(Id::SVR, Id::OUT, &[Id::DAC, Id::FFT])
}

fn main() {
    solutions::main_v1(part1, part2);
}

struct Lines(HashMap<Id, Outputs>);

impl Lines {
    fn successors(&self, id: Id) -> impl Iterator<Item = Id> + use<'_> {
        self.0
            .get(&id)
            .into_iter()
            .flat_map(|outputs| outputs.0.iter().copied())
    }

    fn count_paths(&self, source: Id, target: Id) -> usize {
        self.count_paths_that_visit(source, target, &[])
    }

    fn count_paths_that_visit(&self, source: Id, target: Id, must_visit: &[Id]) -> usize {
        let graph = from_neighbors(|&id| self.successors(id));
        let mut reaches_target = HashMap::new();
        match graph.dag_fold(
            source,
            &mut reaches_target,
            |&id| Ok::<_, Infallible>((id == target).then_some(true)),
            |_, children| Ok(children.into_iter().any(|(_, reaches)| reaches)),
        ) {
            Err(DagError::Cycle(_)) => {
                return graph
                    .count_simple_paths(source, |path| {
                        (path.last() == Some(&target)).then(|| {
                            usize::from(
                                must_visit
                                    .iter()
                                    .all(|id| path[..path.len() - 1].contains(id)),
                            )
                        })
                    })
                    .expect("reactor path count overflow");
            }
            Ok(false) => return 0,
            Ok(true) => {}
            Err(DagError::Evaluate(never)) => match never {},
        }

        assert!(must_visit.len() < 64, "too many required visits");
        let full = (1u64 << must_visit.len()) - 1;
        let reaches_target = &reaches_target;
        let product = from_neighbors(|&(id, mask): &(Id, u64)| {
            let mask = must_visit
                .iter()
                .enumerate()
                .fold(mask, |mask, (i, &required)| {
                    mask | (u64::from(required == id) << i)
                });
            self.successors(id)
                .filter(move |child| reaches_target[child])
                .map(move |child| (child, mask))
        });
        product
            .count_dag_paths((source, 0), &mut HashMap::new(), |&(id, mask)| {
                (id == target).then_some(usize::from(mask == full))
            })
            .expect("reactor path count failed")
    }
}

impl FromStr for Lines {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut map = HashMap::new();
        for line in s.lines() {
            let Line { device, outputs } = line.parse()?;
            map.insert(device, outputs);
        }

        Ok(Lines(map))
    }
}

struct Line {
    device: Id,
    outputs: Outputs,
}

impl Display for Line {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: ", self.device)?;
        write!(f, "{}", self.outputs)
    }
}

impl FromStr for Line {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (device, outputs) = s.split_once(": ").ok_or(())?;
        Ok(Line {
            device: device.parse()?,
            outputs: outputs.parse()?,
        })
    }
}

struct Outputs(Vec<Id>);

impl FromStr for Outputs {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let outputs = s.split(' ').map(str::parse).try_collect()?;
        Ok(Outputs(outputs))
    }
}

impl Display for Outputs {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (i, output) in self.0.iter().enumerate() {
            if i > 0 {
                write!(f, " ")?;
            }

            write!(f, "{}", output)?;
        }
        Ok(())
    }
}

/// An identifier consisting of three lowercase ASCII letters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Id(u16);

impl Id {
    pub const YOU: Self = Id::new(*b"you");
    pub const OUT: Self = Id::new(*b"out");
    pub const DAC: Self = Id::new(*b"dac");
    pub const FFT: Self = Id::new(*b"fft");
    pub const SVR: Self = Id::new(*b"svr");

    /// Creates a new identifier from an array of three bytes.
    const fn new(bytes: [u8; 3]) -> Self {
        let [a, b, c] = bytes;
        let first = (a - b'a') as u16;
        let second = (b - b'a') as u16;
        let third = (c - b'a') as u16;
        Id(first * (26 * 26) + second * 26 + third)
    }

    /// Returns the identifier as an array of three characters.
    fn id(&self) -> [char; 3] {
        let first = ((self.0 / 676) % 26) as u8 + b'a';
        let second = ((self.0 / 26) % 26) as u8 + b'a';
        let third = (self.0 % 26) as u8 + b'a';
        [first as char, second as char, third as char]
    }
}

impl TryFrom<[u8; 3]> for Id {
    type Error = ();

    fn try_from(value: [u8; 3]) -> Result<Self, Self::Error> {
        if !value.iter().all(|b| b.is_ascii_lowercase()) {
            return Err(());
        }

        Ok(Id::new(value))
    }
}

impl FromStr for Id {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (bytes, _) = s.as_bytes().split_first_chunk().ok_or(())?;
        Self::try_from(*bytes)
    }
}

impl Display for Id {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let [a, b, c] = self.id();
        write!(f, "{}{}{}", a, b, c)
    }
}

#[cfg(test)]
mod tests {
    use solutions::setup_tracing;

    use super::*;

    #[test]
    fn cyclic_paths_depend_on_the_active_ancestors() {
        let lines: Lines = "you: aaa bbb\naaa: bbb out\nbbb: aaa out\nout: you"
            .parse()
            .unwrap();
        let a = "aaa".parse().unwrap();
        let b = "bbb".parse().unwrap();
        assert_eq!(lines.count_paths(Id::YOU, Id::OUT), 4);
        assert_eq!(lines.count_paths_that_visit(Id::YOU, Id::OUT, &[a, b]), 2);
    }

    #[test]
    fn part1_example() {
        let input = include_str!("../../data/examples/2025/11/1.txt");
        assert_eq!(5, part1(input));
    }

    #[test]
    fn part2_example() {
        setup_tracing();
        let input = include_str!("../../data/examples/2025/11/2.txt");
        assert_eq!(2, part2(input));
    }
}
