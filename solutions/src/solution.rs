use core::{
    fmt::{Debug, Display},
    str::FromStr,
};
use std::io::BufRead;

/// A puzzle input parsed once and shared by both parts.
///
/// The type represents the parsed input.
///
/// The two answers may have different types and each mutably borrow from the parsed input.
/// The return type can be refined to write tests against example input.
///
/// To customize behavior:
/// - Override [`Self::parse`] to change the parsing step. Useful if you can calculate
///   the output directly from the input string without a full [`String`] allocation.
/// - Override [`Self::run`] to change how the problem runs from the provided input.
///   Useful if the puzzle is non-standard, such as a different number of parts.
///
/// ```
/// use core::str::FromStr;
/// use solutions::Solution;
///
/// struct Puzzle(String);
///
/// impl FromStr for Puzzle {
///     type Err = !;
///
///     fn from_str(input: &str) -> Result<Self, Self::Err> {
///         Ok(Self(input.to_owned()))
///     }
/// }
///
/// #[allow(refining_impl_trait)]
/// impl Solution for Puzzle {
///     fn part1(&mut self) -> usize {
///         self.0.len()
///     }
///
///     fn part2(&mut self) -> &str {
///         &self.0
///     }
/// }
///
/// let mut puzzle: Puzzle = "answer".parse().unwrap();
/// assert_eq!(puzzle.part1(), 6);
/// assert_eq!(puzzle.part2().to_string(), "answer");
/// ```
pub trait Solution: FromStr<Err: Debug> {
    /// Run the solution from the puzzle input.
    ///
    /// By default, this calls [`Self::parse`] with the input, unwrapping the result,
    /// then calls [`part1`][Self::part1] and [`part2`][Self::part2] in order, logging
    /// the results.
    ///
    /// This method can be overridden to change this flow.
    fn run(input: impl BufRead) {
        let mut solution = Self::parse(input).unwrap();
        println!("{}", solution.part1());
        println!("{}", solution.part2());
    }

    /// Parse the `input` into `Self`.
    ///
    /// By default, reads the entire `input` into a [`String`] then calls [`FromStr::from_str`]
    /// of the current type. This method can be be overridden to change this flow.
    fn parse(mut input: impl BufRead) -> Result<Self, Self::Err> {
        let mut text = String::new();
        input.read_to_string(&mut text).unwrap();
        text.parse()
    }

    /// Calculate the solution for part 1 of the puzzle.
    ///
    /// The solution can be any type that's displayable (implements [`Display`]).
    /// The return type can be refined for easier unit testing:
    ///
    /// ```rust
    ///
    /// use core::str::FromStr};
    /// use solutions::{PuzzleOutput, Solution};
    ///
    /// struct Puzzle(String);
    ///
    /// impl FromStr for Puzzle {
    ///     type Err = !;
    ///
    ///     fn from_str(input: &str) -> Result<Self, Self::Err> {
    ///         Ok(Self(input.to_owned()))
    ///     }
    /// }
    ///
    /// #[allow(refining_impl_trait)]
    /// impl Solution for Puzzle {
    ///     fn part1(&mut self) -> usize {
    ///         self.0.len()
    ///     }
    ///
    ///     fn part2(&mut self) -> &str {
    ///         &self.0
    ///     }
    /// }
    ///
    /// let mut puzzle: Puzzle = "answer".parse().unwrap();
    /// assert_eq!(puzzle.part1(), 6);
    /// assert_eq!(puzzle.part2().to_string(), "answer");
    /// ```
    fn part1(&mut self) -> impl Display;

    /// Calculate the solution for part 1 of the puzzle.
    ///
    /// The solution can be any type that's displayable (implements [`Display`]).
    /// The return type can be refined for easier unit testing:
    ///
    /// ```rust
    ///
    /// use core::str::FromStr};
    /// use solutions::{PuzzleOutput, Solution};
    ///
    /// struct Puzzle(String);
    ///
    /// impl FromStr for Puzzle {
    ///     type Err = !;
    ///
    ///     fn from_str(input: &str) -> Result<Self, Self::Err> {
    ///         Ok(Self(input.to_owned()))
    ///     }
    /// }
    ///
    /// #[allow(refining_impl_trait)]
    /// impl Solution for Puzzle {
    ///     fn part1(&mut self) -> usize {
    ///         self.0.len()
    ///     }
    ///
    ///     fn part2(&mut self) -> &str {
    ///         &self.0
    ///     }
    /// }
    ///
    /// let mut puzzle: Puzzle = "answer".parse().unwrap();
    /// assert_eq!(puzzle.part1(), 6);
    /// assert_eq!(puzzle.part2().to_string(), "answer");
    /// ```
    fn part2(&mut self) -> impl Display;
}

/// Setup logging, lock [`std::io::stdin`], then [`run`][Solution::run].
///
/// ```rust
/// use solutions::Solution;
///
/// struct Puzzle(String);
/// impl FromStr for Puzzle {
///     type Err = !;
///     fn from_str(s: &str) -> Result<Self, Self::Err> {
///         Ok(Self(s.to_owned()))
///     }
/// }
///
/// impl Solution for Puzzle {
///     fn part1(&mut self) -> usize {
///         self.0.len()
///     }
///
///     fn part2(&mut self) -> &str {
///         self.0.as_str()
///     }
/// }
///
/// fn main() {
///     solutions::main::<MySolution>();
/// }
/// ```
pub fn main<S: Solution>() {
    crate::setup_tracing();
    let stdin = std::io::stdin().lock();
    S::run(stdin);
}
