//! Day 7: Lava Flows
//!
//! https://adventofcode.com/2026/day/7

use bevy_math::{IVec2, U64Vec2};
use core::{borrow::Borrow, fmt::Display, num::ParseIntError, str::FromStr};
use solutions::Solution;
use std::collections::HashMap;
use tracing::{debug, instrument};
use z3::{
    Solver,
    ast::{Int, Real},
};

#[allow(refining_impl_trait)]
impl Solution for Instructions {
    #[instrument(skip(self), level = "debug")]
    fn part1(&mut self) -> U64Vec2 {
        debug!("{}", self);
        self.find("SHOVEL")
    }

    #[instrument(skip(self), level = "debug")]
    fn part2(&mut self) -> U64Vec2 {
        let solver = Solver::new();
        fn coordinates(name: &Name) -> (Real, Real) {
            (
                Real::new_const(format!("{name}_x")),
                Real::new_const(format!("{name}_y")),
            )
        }

        for Instruction { name, location } in &self.original {
            let (x, y) = coordinates(name);
            match location {
                Location::Absolute(position) => {
                    solver.assert(x.eq(Int::from_u64(position.x).to_real()));
                    solver.assert(y.eq(Int::from_u64(position.y).to_real()));
                }
                Location::Relative(offset, other) => {
                    let (other_x, other_y) = coordinates(other);
                    let dx = Int::from_i64(offset.x.into()).to_real();
                    let dy = Int::from_i64(offset.y.into()).to_real();
                    solver.assert(x.eq(other_x + dx));
                    solver.assert(y.eq(other_y + dy));
                }
                Location::Between(a, b) => {
                    let (a_x, a_y) = coordinates(a);
                    let (b_x, b_y) = coordinates(b);
                    let two = Real::from_rational(2, 1);
                    solver.assert((&x * &two).eq(a_x + b_x));
                    solver.assert((&y * &two).eq(a_y + b_y));
                }
            }
        }

        // match solver.check() {
        //     z3::SatResult::Sat => {}
        //     z3::SatResult::Unknown => panic!("Location instructions contradict each other."),
        //     z3::SatResult::Unsat => {
        //         panic!("Solver could not decide: {:?}", solver.get_reason_unknown())
        //     }
        // }

        let (x, y) = coordinates(&Name("X".into()));
        let xy = solver
            .check_and_get_model([x.to_int(), y.to_int()], false)
            .unwrap()
            .map(|i| i.as_u64().unwrap());

        xy.into()
    }
}

fn main() {
    solutions::main::<Instructions>()
}

struct Instructions {
    original: Vec<Instruction>,
    lookup: HashMap<Name, Location>,
}

impl FromStr for Instructions {
    type Err = !;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(s.lines().flat_map(Instruction::from_str).collect())
    }
}

impl FromIterator<Instruction> for Instructions {
    fn from_iter<I: IntoIterator<Item = Instruction>>(iter: I) -> Self {
        let original: Vec<_> = iter.into_iter().collect();
        let lookup = original
            .iter()
            .cloned()
            .map(|Instruction { name, location }| (name, location))
            .collect();

        Self { original, lookup }
    }
}

impl Display for Instructions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for line in self.original.iter() {
            writeln!(f, "{}", line)?;
        }

        Ok(())
    }
}

impl Instructions {
    /// Find the location of `source`
    fn find(&self, source: &str) -> U64Vec2 {
        use aoc_graph::{DagExt, from_neighbors};
        let (root, _) = self.lookup.get_key_value(source).expect("unknown location");
        let graph = from_neighbors(|&id: &&Name| {
            match self.lookup.get(id) {
                Some(Location::Relative(_, name)) => [Some(name), None],
                Some(Location::Between(a, b)) => [Some(a), Some(b)],
                _ => [None, None],
            }
            .into_iter()
            .flatten()
        });
        graph
            .dag_fold(
                root,
                &mut HashMap::<_, U64Vec2>::new(),
                |_| Ok::<_, &Name>(None),
                |&id, inputs| {
                    Ok(match self.lookup.get(id).ok_or(id)? {
                        Location::Absolute(position) => *position,
                        Location::Relative(offset, _) => {
                            (inputs[0].1.as_i64vec2() + offset.as_i64vec2()).as_u64vec2()
                        }
                        Location::Between(_, _) => (inputs[0].1 + inputs[1].1) / 2,
                    })
                },
            )
            .expect("invalid location dependency")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Instruction {
    name: Name,
    location: Location,
}

impl FromStr for Instruction {
    type Err = ParseLocationError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (name, s) = s
            .split_once(" is ")
            .ok_or(ParseLocationError::UnexpectedFormat)?;

        Ok(Self {
            name: name.parse().into_ok(),
            location: s.parse()?,
        })
    }
}

impl Display for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} is {}", self.name, self.location)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Name(String);

impl FromStr for Name {
    type Err = !;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(s.to_string()))
    }
}

impl Display for Name {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl Borrow<str> for Name {
    fn borrow(&self) -> &str {
        self.0.borrow()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Location {
    Absolute(U64Vec2),
    Relative(IVec2, Name),
    Between(Name, Name),
}

impl FromStr for Location {
    type Err = ParseLocationError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use ParseLocationError::*;
        if let Some((_, s)) = s.split_once("at ") {
            let (a, b) = s.split_once(',').ok_or(UnexpectedFormat)?;
            Ok(Self::Absolute(U64Vec2 {
                x: a.parse()?,
                y: b.parse()?,
            }))
        } else if let Some((_, s)) = s.split_once("between ") {
            let (a, b) = s.split_once(" and ").ok_or(UnexpectedFormat)?;
            Ok(Self::Between(a.parse().into_ok(), b.parse().into_ok()))
        } else {
            let (s, other) = s.split_once(" from ").ok_or(UnexpectedFormat)?;
            let (a, b) = s.split_once(',').ok_or(UnexpectedFormat)?;
            Ok(Self::Relative(
                IVec2 {
                    x: a.parse()?,
                    y: b.parse()?,
                },
                other.parse().into_ok(),
            ))
        }
    }
}

impl Display for Location {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Absolute(U64Vec2 { x, y }) => write!(f, "at {},{}", x, y),
            Self::Relative(IVec2 { x, y }, name) => write!(f, "{:+},{:+} from {}", x, y, name),
            Self::Between(a, b) => write!(f, "between {} and {}", a, b),
        }
    }
}

#[derive(Debug, thiserror::Error)]
enum ParseLocationError {
    #[error("The input was an unexpected format")]
    UnexpectedFormat,
    #[error("Could not parse integer: {0}")]
    ParseInt(#[from] ParseIntError),
}

#[cfg(test)]
mod tests {
    use solutions::setup_tracing;

    use super::*;
    #[test]
    fn part1_example() {
        setup_tracing();
        let input = include_str!("../../data/examples/2026/07/1.txt");
        let mut instructions: Instructions = input.parse().unwrap();
        assert_eq!(U64Vec2 { x: 10185, y: 13797 }, instructions.part1());
    }
}
