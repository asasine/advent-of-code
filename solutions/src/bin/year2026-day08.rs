//! Day 8: Word Pass
//!
//! https://adventofcode.com/2026/day/8

use core::str::FromStr;
use itertools::Itertools;
use tracing::{debug, instrument};

#[instrument(skip(input), level = "debug")]
fn part1(input: &str) -> String {
    let parameters: Parameters = input.parse().into_ok();
    debug!(?parameters);
    parameters.password_word()
}

#[instrument(skip(input), level = "debug")]
fn part2(input: &str) -> String {
    let mut parameters: Parameters = input.parse().into_ok();
    parameters.start += 100000000000000;
    debug!(?parameters);
    parameters.password_word()
}

fn main() {
    solutions::main(part1, part2);
}

#[derive(Debug)]
struct Parameters {
    /// The password starting seed.
    seed: String,

    /// The 0-based index that the password word starts at.
    ///
    /// Note that the puzzle input is 1-based, so this has been adjusted while parsing.
    start: usize,

    /// The length of the password word.
    length: usize,
}

impl Parameters {
    fn password_word(&self) -> String {
        let word_positions = self.start..(self.start + self.length);
        word_positions.map(|p| self.seed_char(p)).collect()
    }

    /// Find the minimum number of steps necessary to have a password word seed at least `p` long.
    fn min_steps(&self, p: usize) -> usize {
        if p < self.seed.len() {
            0
        } else {
            // L_k = L_0 + sum(..=k); solved with quadractic
            (((1 + 8 * (p - self.seed.len())).isqrt() - 1) / 2) + 1
        }
    }

    /// Calculate the length of the password seed after `n` growth steps.
    fn length_at(&self, n: usize) -> usize {
        self.seed.len() + (n * (n + 1)) / 2
    }

    /// Get the index of the seed that the given position `p` derives to.
    fn seed_index(&self, p: usize) -> usize {
        if p < self.seed.len() {
            p
        } else {
            let n = self.min_steps(p);
            let l = self.length_at(n - 1);
            self.seed_index(2 * n - 2 - (p - l))
        }
    }

    /// Get the character of the seed that the given position `p` derives to.
    fn seed_char(&self, p: usize) -> char {
        self.seed.as_bytes()[self.seed_index(p)].into()
    }
}

impl FromStr for Parameters {
    type Err = !;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let [seed, start, length] = s.trim().lines().collect_array().unwrap();
        let seed = seed.strip_prefix("Seed: ").unwrap().to_owned();
        let start: usize = start
            .strip_prefix("Password start: ")
            .unwrap()
            .parse()
            .unwrap();

        let length = length
            .strip_prefix("Password length: ")
            .unwrap()
            .parse()
            .unwrap();

        Ok(Self {
            seed,
            start: start - 1,
            length,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        let input = include_str!("../../data/examples/2026/08/1.txt");
        assert_eq!("dceacbed", part1(input));
    }

    #[test]
    fn part2_example() {
        let input = include_str!("../../data/examples/2026/08/1.txt");
        assert_eq!("edebcaac", part2(input));
    }
}
