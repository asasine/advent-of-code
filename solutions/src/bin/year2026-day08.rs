//! Day 8: Word Pass
//!
//! https://adventofcode.com/2026/day/8

use core::str::FromStr;
use itertools::Itertools;
use tracing::{debug, info, instrument};

#[instrument(skip(input), level = "debug")]
fn part1(input: &str) -> String {
    let parameters: Parameters = input.parse().into_ok();
    debug!(?parameters);
    parameters.password_word()
}

#[instrument(skip(input), level = "debug")]
fn part2(input: &str) -> String {
    let parameters: Parameters = input.parse().into_ok();
    debug!(?parameters);
    parameters.password_word_with_start_offset(100000000000000)
}

fn main() {
    solutions::main(part1, part2);
}

#[derive(Debug)]
struct Parameters {
    seed: String,
    start: usize,
    length: usize,
}

impl Parameters {
    fn password_word(&self) -> String {
        self.password_word_with_start_offset(0)
    }

    fn password_word_with_start_offset(&self, offset: usize) -> String {
        let mut generator = PasswordWordGenerator {
            word: self.seed.clone(),
            n: 1,
            start: self.start + offset,
            length: self.length,
        };

        loop {
            match generator.get_word() {
                Some(word) => return word.to_string(),
                None => generator.grow(),
            }
        }
    }
}

struct PasswordWordGenerator {
    word: String,
    n: usize,
    start: usize,
    length: usize,
}

impl PasswordWordGenerator {
    fn get_word(&self) -> Option<&str> {
        self.word
            .get(self.start - 1..(self.start - 1 + self.length))
    }

    fn grow(&mut self) {
        let to_add = self.next_extension().chars().rev().collect::<String>();
        self.n += 1;
        self.word.push_str(to_add.as_str());
    }

    fn next_extension(&self) -> &str {
        let range = (self.n - 1)..(self.n - 1 + self.n);
        self.word.get(range).unwrap()
    }
}

impl FromStr for Parameters {
    type Err = !;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let [seed, start, length] = s.trim().lines().collect_array().unwrap();
        let seed = seed.strip_prefix("Seed: ").unwrap().to_owned();
        let start = start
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
            start,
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
