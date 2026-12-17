//! Day 11: Sprawling Warehouse
//!
//! https://adventofcode.com/2026/day/11

#![feature(vec_peek_mut)]

use core::{fmt::Display, num::ParseIntError, range::RangeInclusive, str::FromStr};

use derive::ParseChar;
use itertools::Itertools;
use tracing::{instrument, trace};

#[instrument(skip(input), level = "debug")]
fn part1(input: &str) -> i64 {
    input
        .lines()
        .flat_map(Instruction::from_str)
        .inspect(|instruction| trace!("{}", instruction))
        .fold(2026, |acc, instruction| instruction.execute(acc))
}

#[instrument(skip(input), level = "debug")]
fn part2(input: &str) -> usize {
    let instructions = input.lines().flat_map(Instruction::from_str).collect_vec();
    let mut next = Vec::from([RangeInclusive {
        start: 2026,
        last: 2026,
    }]);

    fn count_all(i: impl IntoIterator<Item = RangeInclusive<i64>>) -> usize {
        i.into_iter().map(|r| r.iter().count()).sum()
    }

    for instruction in instructions.iter().rev() {
        trace!("{}", instruction);
        let mut this = Vec::new();
        for input in next {
            let inputs = instruction.inputs_for(input);
            this.extend(inputs);
        }

        this.sort_unstable_by_key(|r| r.start);
        next = this
            .into_iter()
            .fold(Vec::<RangeInclusive<i64>>::new(), |mut acc, next| {
                match acc.peek_mut() {
                    Some(mut last) => {
                        if last.last >= next.start - 1 {
                            last.last = last.last.max(next.last);
                        } else {
                            acc.push(next);
                        }
                    }
                    None => acc.push(next),
                };

                acc
            });

        trace!(
            "Found {} input ranges, {} values",
            next.len(),
            count_all(next.iter().copied())
        );

        trace!("{:?}", next);
    }

    count_all(next)
}

fn main() {
    solutions::main(part1, part2);
}

#[derive(Debug)]
struct Instruction {
    statement: Statement,
    condition: Option<Condition>,
}

impl Instruction {
    fn execute(&self, acc: i64) -> i64 {
        if let Some(condition) = self.condition.as_ref() {
            if condition.cmp(acc) {
                self.statement.apply(acc)
            } else {
                acc
            }
        } else {
            self.statement.apply(acc)
        }
    }

    /// Calculate all inputs that would produce any value in the range of `outputs`.
    fn inputs_for(
        &self,
        outputs: RangeInclusive<i64>,
    ) -> impl IntoIterator<Item = RangeInclusive<i64>> {
        let undone = self.statement.undo_range(outputs);
        let clamped = if let Some(condition) = self.condition.as_ref() {
            let (executed, _) = condition.partition(undone);
            let (_, skipped) = condition.partition(outputs);
            [executed, skipped]
        } else {
            [Some(undone), None]
        };

        clamped.into_iter().flatten()
    }
}

#[derive(Debug, thiserror::Error)]
enum ParseInstructionError {
    #[error("Missing the 'acc = ' prefix")]
    MissingPrefix,
    #[error("Missing the lefthand side")]
    MissingLefthandSide,
    #[error("Missing the operator")]
    MissingOperator,
    #[error("Invalid integer")]
    InvalidInteger(#[from] ParseIntError),
    #[error("Invalid operand: \"{0}\"")]
    InvalidOperand(String),
    #[error("Missing the ' if acc ' condition prefix: \"{0}\"")]
    MissingConditionPrefix(String),
    #[error("Missing the condition operand: \"{0}\"")]
    MissingConditionOperand(String),
    #[error("Invalid condition operand: '{0}'")]
    InvalidConditionOperand(char),
}

impl FromStr for Instruction {
    type Err = ParseInstructionError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use ParseInstructionError::*;
        let s = s.strip_prefix("acc = ").ok_or(MissingPrefix)?;
        let (lhs, s) = s.split_once(' ').ok_or(MissingLefthandSide)?;
        let (operator, s) = s.split_once(' ').ok_or(MissingOperator)?;
        let (rhs, s) = s.split_once(' ').unwrap_or((s, ""));

        let statement = match operator {
            "+" => Statement::Add(rhs.parse()?),
            "-" => Statement::Sub(lhs.parse()?),
            operand => return Err(InvalidOperand(operand.into())),
        };

        let condition = if s.is_empty() {
            None
        } else {
            let s = s
                .strip_prefix("if acc ")
                .ok_or_else(|| MissingConditionPrefix(s.into()))?;

            let (op, value) = s
                .split_once(' ')
                .ok_or_else(|| MissingConditionOperand(s.into()))?;

            let op = op
                .chars()
                .next()
                .ok_or_else(|| MissingConditionOperand(s.into()))?;

            Some(Condition {
                op: op.try_into().map_err(InvalidConditionOperand)?,
                value: value.parse()?,
            })
        };

        Ok(Instruction {
            statement,
            condition,
        })
    }
}

impl Display for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "acc = {}", self.statement)?;
        if let Some(condition) = self.condition.as_ref() {
            write!(f, " if {}", condition)?;
        }

        Ok(())
    }
}

#[derive(Debug)]
enum Statement {
    Add(i64),
    Sub(i64),
}

impl Statement {
    fn apply(&self, acc: i64) -> i64 {
        match self {
            Self::Add(value) => acc + value,
            Self::Sub(value) => value - acc,
        }
    }

    fn undo_range(&self, output: RangeInclusive<i64>) -> RangeInclusive<i64> {
        match self {
            Self::Add(value) => RangeInclusive {
                start: output.start - value,
                last: output.last - value,
            },
            Self::Sub(value) => RangeInclusive {
                start: value - output.last, // endpoints reverse
                last: value - output.start,
            },
        }
    }
}

impl Display for Statement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Add(value) => write!(f, "acc + {}", value),
            Self::Sub(value) => write!(f, "{} - acc", value),
        }
    }
}

#[derive(Debug)]
struct Condition {
    op: Operand,
    value: i64,
}

impl Condition {
    /// Compare `value` with this [`Condition`].
    fn cmp(&self, value: i64) -> bool {
        match self.op {
            Operand::Less if value < self.value => true,
            Operand::Greater if value > self.value => true,
            _ => false,
        }
    }

    /// Partition a range on this condition, returning the matching and non-matching partitions, respectively.
    ///
    /// If a partition would be empty, [`None`] is returned instead.
    fn partition(
        &self,
        range: RangeInclusive<i64>,
    ) -> (Option<RangeInclusive<i64>>, Option<RangeInclusive<i64>>) {
        match self.op {
            Operand::Less => {
                if range.start < self.value {
                    if range.last < self.value {
                        (Some(range), None)
                    } else {
                        (
                            Some(RangeInclusive {
                                start: range.start,
                                last: self.value - 1,
                            }),
                            Some(RangeInclusive {
                                start: self.value,
                                last: range.last,
                            }),
                        )
                    }
                } else {
                    (None, Some(range))
                }
            }
            Operand::Greater => {
                if range.last > self.value {
                    if range.start > self.value {
                        (Some(range), None)
                    } else {
                        (
                            Some(RangeInclusive {
                                start: self.value + 1,
                                last: range.last,
                            }),
                            Some(RangeInclusive {
                                start: range.start,
                                last: self.value,
                            }),
                        )
                    }
                } else {
                    (None, Some(range))
                }
            }
        }
    }
}

impl Display for Condition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "acc {} {}", self.op, self.value)
    }
}

#[derive(Debug, ParseChar)]
enum Operand {
    #[char('<')]
    Less,
    #[char('>')]
    Greater,
}

#[cfg(test)]
mod tests {
    use solutions::setup_tracing;

    use super::*;

    #[test]
    fn part1_example() {
        let input = include_str!("../../data/examples/2026/11/1.txt");
        assert_eq!(3545, part1(input));
    }

    #[test]
    fn part2_example() {
        setup_tracing();
        let input = include_str!("../../data/examples/2026/11/1.txt");
        assert_eq!(40, part2(input));
    }

    mod condition {
        use super::*;
        use Operand::*;

        fn new(op: Operand, value: i64) -> Condition {
            Condition { op, value }
        }

        #[test]
        fn cmp() {
            assert!(!new(Less, 0).cmp(1));
            assert!(!new(Less, 0).cmp(0));
            assert!(new(Less, 0).cmp(-1));
            assert!(new(Greater, 0).cmp(1));
            assert!(!new(Greater, 0).cmp(0));
            assert!(!new(Greater, 0).cmp(-1));
        }

        #[test]
        fn partition() {
            macro_rules! assert_partition_eq {
                ($condition:expr, $range:expr, $expected:expr $(,)?) => {{
                    let condition = $condition;
                    let input_range: RangeInclusive<i64> = $range.into();
                    assert_eq!(
                        $condition.partition(input_range.clone()),
                        $expected,
                        "condition: {:?}, input range: {:?}",
                        condition,
                        input_range
                    );
                }};
            }

            assert_partition_eq!(
                new(Less, 10),
                5..=15,
                (Some((5..=9).into()), Some((10..=15).into())),
            );

            assert_partition_eq!(new(Less, 10), 10..=15, (None, Some((10..=15).into())),);
            assert_partition_eq!(new(Less, 10), 5..=9, (Some((5..=9).into()), None),);

            assert_partition_eq!(
                new(Greater, 10),
                5..=15,
                (Some((11..=15).into()), Some((5..=10).into())),
            );

            assert_partition_eq!(new(Greater, 10), 5..=10, (None, Some((5..=10).into())),);
            assert_partition_eq!(new(Greater, 10), 11..=15, (Some((11..=15).into()), None),);
        }
    }

    mod instruction {
        use super::*;

        #[test]
        fn inputs_for() {
            assert_eq!(
                vec![
                    RangeInclusive { start: -3, last: 2 },
                    RangeInclusive { start: 7, last: 12 }
                ],
                Instruction {
                    statement: Statement::Add(10),
                    condition: Some(Condition {
                        op: Operand::Less,
                        value: 5
                    })
                }
                .inputs_for(RangeInclusive { start: 7, last: 12 })
                .into_iter()
                .collect::<Vec<_>>()
            )
        }
    }
}
