//! Day 5: Rhythmic Factory
//!
//! https://adventofcode.com/2026/day/5

#![feature(integer_widen_truncate)]

use core::{
    fmt::Display,
    num::{NonZeroU8, ParseIntError},
    str::FromStr,
};
use regex::{Captures, Regex};
use std::{
    collections::{HashSet, vec_deque::VecDeque},
    sync::LazyLock,
};
use tracing::{debug, instrument};

static RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\[(?<replace>(?<a>\d)->(?<b>\d))|(?:(?<append>\d+))|(?:\*(?<multiply>\d+))|(?:/(?<divide>\d+))|(?<octal>oct)|(?<backspace>bksp)\] ?").unwrap()
});

#[instrument(skip(input), level = "debug")]
fn part1(input: &str) -> usize {
    let buttons: Buttons = input.parse().unwrap();
    debug!("{}", buttons);
    buttons
        .every_reachable_screen(Some(3))
        .iter()
        .inspect(|screen| debug!(?screen))
        .map(|s| s.0 as u64)
        .sum::<u64>() as usize
}

#[instrument(skip(input), level = "debug")]
fn part2(input: &str) -> usize {
    let buttons: Buttons = input.parse().unwrap();
    buttons
        .every_reachable_screen(None)
        .iter()
        .map(|s| s.0 as u64)
        .sum::<u64>() as usize
}

fn main() {
    solutions::main(part1, part2);
}

#[derive(Debug, Clone, Copy)]
enum Button {
    Append(u8),
    Multiply(u8),
    Divide(NonZeroU8),
    Replace(u8, u8),
    Octal,
    Backspace,
}

impl<'a> TryFrom<Captures<'a>> for Button {
    type Error = TryFromCaptureError;

    fn try_from(capture: Captures<'a>) -> Result<Self, Self::Error> {
        if let Some(append) = capture.name("append") {
            let a = append.as_str().parse()?;
            Ok(Self::Append(a))
        } else if let Some(multiply) = capture.name("multiply") {
            let a = multiply.as_str().parse()?;
            Ok(Self::Multiply(a))
        } else if let Some(divide) = capture.name("divide") {
            let a = divide.as_str().parse()?;
            Ok(Self::Divide(a))
        } else if let Some(_replace) = capture.name("replace") {
            let a = capture.name("a").unwrap().as_str().parse()?;
            let b = capture.name("b").unwrap().as_str().parse()?;
            Ok(Self::Replace(a, b))
        } else if let Some(_octal) = capture.name("octal") {
            Ok(Self::Octal)
        } else if let Some(_backspace) = capture.name("backspace") {
            Ok(Self::Backspace)
        } else {
            Err(TryFromCaptureError::MissingCaptureGroup)
        }
    }
}

#[derive(Debug, thiserror::Error)]
enum TryFromCaptureError {
    #[error("An expected capture group was missing")]
    MissingCaptureGroup,

    #[error("An invalid integer was provided")]
    InvalidInteger(#[from] ParseIntError),
}

impl Display for Button {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[")?;
        match self {
            Self::Append(a) => write!(f, "{}", a)?,
            Self::Multiply(a) => write!(f, "*{}", a)?,
            Self::Divide(a) => write!(f, "/{}", a)?,
            Self::Replace(a, b) => write!(f, "{}->{}", a, b)?,
            Self::Octal => write!(f, "oct")?,
            Self::Backspace => write!(f, "bksp")?,
        }

        write!(f, "]")?;
        Ok(())
    }
}

struct Buttons(Vec<Button>);

impl FromStr for Buttons {
    type Err = !;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let buttons = RE.captures_iter(s).flat_map(Button::try_from).collect();
        Ok(Self(buttons))
    }
}

impl Display for Buttons {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for button in self.0.iter() {
            write!(f, "{} ", button)?;
        }

        Ok(())
    }
}

impl Buttons {
    /// Determines every reachable [`Screen`], optionally by some maximum number of presses.
    fn every_reachable_screen(&self, max_presses: Option<usize>) -> HashSet<Screen> {
        let mut queue = VecDeque::from([(Screen(0), 0)]);
        let mut seen = HashSet::from([Screen(0)]);
        while let Some((screen, presses)) = queue.pop_front() {
            if max_presses.is_some_and(|max| presses >= max) {
                continue;
            }

            for &button in self.0.iter() {
                let next = screen.apply(button);
                if seen.insert(next) {
                    queue.push_back((next, presses + 1));
                }
            }
        }

        seen
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Screen(u16);
impl Screen {
    /// Applies a button, leaving the screen unchanged if the result exceeds 9999.
    fn apply(self, button: Button) -> Self {
        let next = match button {
            Button::Append(a) => self.0.saturating_mul(10).saturating_add(a.widen::<u16>()),
            Button::Multiply(a) => self.0.saturating_mul(a.widen::<u16>()),
            Button::Divide(a) => self.0 / a.get().widen::<u16>(),
            Button::Replace(a, b) => self.0.replace_digits(a, b),
            Button::Octal => self.0.into_octal(),
            Button::Backspace => self.0.backspace(),
        };

        if next > 9999 { self } else { Self(next) }
    }
}

trait NumberExt {
    /// Return a new number with its digits replaced with their octal representation.
    /// The return value is not numerically equivalent!
    ///
    /// ```rust
    /// assert_eq!(123u32.into_octal(), 173u32);
    /// assert_eq!(173u32.into_octal(), 255u32);
    /// ```
    fn into_octal(self) -> Self;

    /// Return a new number with any `a` replaced with `b`.
    ///
    /// # Panic
    /// Panics if either `a` or `b` are not in `[0, 9]`.
    fn replace_digits(self, a: u8, b: u8) -> Self;

    /// Remove the rightmost digit. Floors at 0.
    fn backspace(self) -> Self;
}

impl NumberExt for u16 {
    fn into_octal(self) -> Self {
        // let mut octal = 0;
        // let mut num = self;
        // let mut scale = 1;
        // while num > 0 {
        //     let remainder = num.rem_euclid(8);
        //     octal += remainder * scale;
        //     num /= 10;
        //     scale *= 10;
        // }

        // octal

        // naive but it works
        let digits = format!("{:o}", self).to_string();
        digits.parse().unwrap()
    }

    fn replace_digits(self, a: u8, b: u8) -> Self {
        let a = char::from_digit(a as u32, 10).unwrap();
        let b = char::from_digit(b as u32, 10).unwrap();
        let num = self.to_string();
        let mut new = String::new();
        for char in num.chars() {
            if char == a {
                new.push(b);
            } else {
                new.push(char);
            }
        }

        new.parse().unwrap()
    }

    fn backspace(self) -> Self {
        self / 10
    }
}

#[cfg(test)]
mod tests {
    use solutions::setup_tracing;

    use super::*;

    #[test]
    fn part1_example() {
        setup_tracing();
        let input = include_str!("../../data/examples/2026/05/1.txt");
        assert_eq!(4268, part1(input));
    }

    #[test]
    fn part2_example() {
        let input = include_str!("../../data/examples/2026/05/1.txt");
        assert_eq!(35332647, part2(input));
    }

    #[test]
    fn octal() {
        assert_eq!(173, 123.into_octal());
        assert_eq!(255, 173.into_octal());
    }

    #[test]
    fn replace_digits() {
        assert_eq!(101.replace_digits(1, 8), 808);
        assert_eq!(0.replace_digits(0, 8), 8);
    }

    #[test]
    fn backspace() {
        assert_eq!(26.backspace(), 2);
        assert_eq!(2.backspace(), 0);
        assert_eq!(0.backspace(), 0);
    }

    #[test]
    fn apply() {
        assert_eq!(Screen(0).apply(Button::Append(3)), Screen(3));
        assert_eq!(Screen(3).apply(Button::Append(3)), Screen(33));

        assert_eq!(Screen(0).apply(Button::Multiply(11)), Screen(0));
        assert_eq!(Screen(123).apply(Button::Multiply(11)), Screen(1353));

        assert_eq!(
            Screen(118).apply(Button::Divide(const { NonZeroU8::new(7).unwrap() })),
            Screen(16)
        );
        assert_eq!(
            Screen(16).apply(Button::Divide(const { NonZeroU8::new(7).unwrap() })),
            Screen(2)
        );

        assert_eq!(Screen(101).apply(Button::Replace(1, 8)), Screen(808));
        assert_eq!(Screen(0).apply(Button::Replace(0, 8)), Screen(8));

        assert_eq!(Screen(123).apply(Button::Octal), Screen(173));
        assert_eq!(Screen(173).apply(Button::Octal), Screen(255));

        assert_eq!(Screen(26).apply(Button::Backspace), Screen(2));
        assert_eq!(Screen(2).apply(Button::Backspace), Screen(0));
        assert_eq!(Screen(0).apply(Button::Backspace), Screen(0));

        assert_eq!(Screen(8192).apply(Button::Multiply(2)), Screen(8192));
    }
}
