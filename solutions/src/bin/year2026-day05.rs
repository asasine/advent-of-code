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
use std::{collections::vec_deque::VecDeque, sync::LazyLock};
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
        .into_iter()
        .inspect(|screen| debug!(?screen))
        .map(|s| s.0 as u64)
        .sum::<u64>() as usize
}

#[instrument(skip(input), level = "debug")]
fn part2(input: &str) -> usize {
    let buttons: Buttons = input.parse().unwrap();
    buttons
        .every_reachable_screen(None)
        .into_iter()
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
    fn every_reachable_screen(
        &self,
        max_presses: Option<usize>,
    ) -> impl IntoIterator<Item = Screen> {
        let mut queue = VecDeque::from([(Screen(0), 0)]);

        // Screen::apply() ensures the max is 9999 so no need to allocate a HashSet
        let mut seen = [false; 10_000];
        seen[0] = true;
        while let Some((screen, presses)) = queue.pop_front() {
            if max_presses.is_some_and(|max| presses >= max) {
                continue;
            }

            for &button in self.0.iter() {
                let next = screen.apply(button);
                if let Some(seen @ false) = seen.get_mut(next.0 as usize) {
                    *seen = true;
                    queue.push_back((next, presses + 1));
                }
            }
        }

        seen.into_iter().enumerate().filter_map(|(screen, seen)| {
            if seen {
                Some(Screen(screen as u16))
            } else {
                None
            }
        })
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
    /// Panics if either `a` or `b` are not in `[0, 9]`, or the result exceeds `u16::MAX`.
    fn replace_digits(self, a: u8, b: u8) -> Self;

    /// Remove the rightmost digit. Floors at 0.
    fn backspace(self) -> Self;
}

impl NumberExt for u16 {
    fn into_octal(self) -> Self {
        let mut num = self;
        let mut result = 0;
        let mut place = 1;
        while num > 0 {
            result += (num % 8) * place;
            num /= 8;
            if num > 0 {
                place *= 10;
            }
        }

        result
    }

    fn replace_digits(self, a: u8, b: u8) -> Self {
        assert!(a <= 9, "a must be in [0, 9]");
        assert!(b <= 9, "a must be in [0, 9]");
        let a = u32::from(a);
        let b = u32::from(b);
        let mut num = u32::from(self);
        let mut result = 0;
        let mut place = 1;

        loop {
            let digit = num % 10;
            result += if digit == a { b } else { digit } * place;
            num /= 10;
            if num == 0 {
                break;
            }
            place *= 10;
        }

        Self::try_from(result).expect("digit replacement exceeds u16::MAX")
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
