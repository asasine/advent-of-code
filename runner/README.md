# Advent of Code Runner

This crate contains a runner for my [Advent of Code solutions](../solutions/).

The runner assumes each solution is its own binary with the name `year{year}-day{day:02}` (e.g., `year2024-day01`).
Each binary should be runnable with `cargo run --bin ...`.
The runner can either run the current day's solution with `cargo run` or a specific date with `cargo run -- run 2024 01`.

New solutions implement `solutions::Solution` on their parsed input type, which
implements `FromStr`. Its `part1(&self)` and `part2(&self)` methods can return any
`Display` types, including different types for each part or borrowed answers.
Call `solutions::run::<Puzzle>()` from `main` to parse stdin once and print both
answers, one per line. Parsing errors are returned to `main`.

`cargo run daily` generates this structure. Older solutions can continue using
`solutions::main(part1, part2)`.
