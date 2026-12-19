//! Solutions to the Advent of Code puzzles.

#![feature(try_trait_v2, try_trait_v2_residual)]

use core::fmt;
use std::io::IsTerminal;
use tracing::{Level, instrument, subscriber};
use tracing_subscriber::{FmtSubscriber, fmt::format::FmtSpan};

/// Reads the entire stdin into a [`String`].
#[instrument(level = "debug")]
pub fn read_stdin() -> String {
    use std::io::Read;
    let mut input = String::new();
    std::io::stdin()
        .lock()
        .read_to_string(&mut input)
        .expect("Should have been able to read stdin to end");

    input
}

/// Sets up the tracing subscriber for logging.
pub fn setup_tracing() {
    let max_level = if cfg!(debug_assertions) {
        Level::TRACE
    } else {
        Level::DEBUG
    };

    let subscriber = FmtSubscriber::builder()
        .with_max_level(max_level)
        .with_ansi(std::io::stderr().is_terminal())
        .with_writer(std::io::stderr)
        .with_target(false)
        .with_span_events(FmtSpan::ENTER | FmtSpan::CLOSE)
        .finish();

    subscriber::set_global_default(subscriber).expect("setting default subscriber failed");
}

pub fn main<F1, F2, R1, R2>(part1: F1, part2: F2)
where
    F1: Fn(&str) -> R1,
    R1: fmt::Display,
    F2: Fn(&str) -> R2,
    R2: fmt::Display,
{
    setup_tracing();
    let input = read_stdin();
    println!("{}", part1(&input));
    println!("{}", part2(&input));
}

pub mod cmp;
pub mod grid;
pub mod iter;
pub mod num;
pub mod parse;
