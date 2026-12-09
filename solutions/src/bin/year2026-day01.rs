//! Day 1: Dusty Shed
//!
//! https://adventofcode.com/2026/day/1

use itertools::Itertools;
use nom::{IResult, Parser, character::complete::u16};
use solutions::parse::combinators::nd0;
use std::cmp::Reverse;
use std::collections::HashMap;
use tracing::instrument;

#[instrument(skip(input), level = "debug")]
fn part1(input: &str) -> usize {
    product_of_n_by_key(input, 3, Reverse)
}

#[instrument(skip(input), level = "debug")]
fn part2(input: &str) -> usize {
    product_of_n_by_key(input, 3, core::convert::identity)
}

fn numbers(input: &str) -> IResult<&str, Vec<u16>> {
    nd0(u16).parse_complete(input)
}

fn counts(input: &str) -> HashMap<u16, usize> {
    numbers(input).unwrap().1.into_iter().counts()
}

fn product_of_n_by_key<F: FnMut(usize) -> K, K: Ord>(input: &str, n: usize, mut key: F) -> usize {
    let counts = counts(input);
    counts
        .iter()
        .k_smallest_relaxed_by_key(n, |&(_, &count)| key(count))
        .map(|(&key, _)| key as usize)
        .product()
}

fn main() {
    solutions::main_v1(part1, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        let input = include_str!("../../data/examples/2026/01/1.txt");
        assert_eq!(186276, part1(input));
    }

    #[test]
    fn part2_example() {
        let input = include_str!("../../data/examples/2026/01/1.txt");
        assert_eq!(193050, part2(input));
    }
}
