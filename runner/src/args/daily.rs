use clap::{
    error::{ContextKind, ContextValue, ErrorKind},
    CommandFactory,
};

use super::year_day;
use crate::{types::YearDay, Cli};
use std::{path::PathBuf, process::ExitCode};

#[derive(clap::Args, Default)]
pub struct Args {
    #[clap(flatten)]
    yd: year_day::Args,

    /// The file to write the output to.
    ///
    /// If not provided, the destination will be automatically derived from the year and day.
    destination: Option<PathBuf>,

    /// Whether to overwrite the output file if it already exists.
    #[clap(short, long, default_value_t = false)]
    force: bool,
}

impl Args {
    fn contents(yd: &YearDay) -> String {
        let doc = format!("Day {}", yd.day);
        let year = yd.year.0;
        let day = yd.day.0;
        let example_input_include_str =
            format!("../../data/examples/{}/{:02}/1.txt", yd.year, yd.day);

        format!(
            r#"//! {doc}
//!
//! https://adventofcode.com/{year}/day/{day}

use std::str::FromStr;
use solutions::Solution;
use tracing::instrument;

struct Puzzle;

impl FromStr for Puzzle {{
    type Err = !;

    fn from_str(_input: &str) -> Result<Self, Self::Err> {{
        Ok(Self)
    }}
}}

#[allow(refining_impl_trait)]
impl Solution for Puzzle {{
    #[instrument(skip(self), level = "debug")]
    fn part1(&self) -> usize {{
        0
    }}

    #[instrument(skip(self), level = "debug")]
    fn part2(&self) -> usize {{
        0
    }}
}}

fn main() -> Result<(), <Puzzle as FromStr>::Err> {{
    solutions::run::<Puzzle>()
}}

#[cfg(test)]
mod tests {{
    use super::*;

    #[test]
    fn part1_example() {{
        let input = include_str!("{example_input_include_str}");
        let mut puzzle: Puzzle = input.parse().unwrap();
        assert_eq!(0, puzzle.part1());
    }}

    #[test]
    fn part2_example() {{
        let input = include_str!("{example_input_include_str}");
        let mut puzzle: Puzzle = input.parse().unwrap();
        puzzle.part1();
        assert_eq!(0, puzzle.part2());
    }}
}}
"#
        )
    }

    pub fn run(self) -> Result<ExitCode, clap::Error> {
        let yd = self.yd.validate()?;
        eprintln!("Scaffolding for year {}, day {}...", yd.year, yd.day);

        let destination = self.destination.unwrap_or_else(|| {
            let mut path = PathBuf::new();
            path.push("solutions");
            path.push("src");
            path.push("bin");
            path.push(format!("year{}-day{:02}.rs", yd.year, yd.day));
            path
        });

        if destination.exists() && !self.force {
            let mut error = Cli::command().error(
                ErrorKind::ValueValidation,
                format!(
                    "a solution already exists for year {}, day {}: {}. Did you mean to use --force or provide a date?",
                    yd.year,
                    yd.day,
                    destination.display()
                ),
            );

            // NOTE: context isn't printed to the user by default, so it's also included i nthe error message above
            error.insert(
                ContextKind::SuggestedArg,
                ContextValue::String("use --overwrite to overwrite the existing file".into()),
            );

            return Err(error);
        }

        let contents = Self::contents(&yd);
        std::fs::write(&destination, contents)
            .map_err(|e| Cli::command().error(ErrorKind::Io, e))?;

        eprintln!("Wrote to {}", destination.display());

        Ok(ExitCode::SUCCESS)
    }
}
