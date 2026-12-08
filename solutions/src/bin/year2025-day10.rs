//! Day 10: Factory
//!
//! https://adventofcode.com/2025/day/10

use aoc_graph::{bfs_to, from_edges};
use core::{fmt::Display, num::ParseIntError, str::FromStr};
use itertools::Itertools;
use tracing::{instrument, trace, warn};
use z3::Optimize;

#[instrument(skip(input), level = "debug")]
fn part1(input: &str) -> usize {
    let machines: Vec<Machine> = input.lines().map(str::parse).try_collect().unwrap();
    machines
        .iter()
        .map(|machine| {
            machine
                .find_shortest_button_sequence_for_lights()
                .map(|seq| seq.len())
                .unwrap_or(0)
        })
        .sum::<usize>()
}

#[instrument(skip(input), level = "debug")]
fn part2(input: &str) -> usize {
    let machines: Vec<Machine> = input.lines().map(str::parse).try_collect().unwrap();
    machines
        .iter()
        .map(|machine| {
            machine
                .find_shortest_button_sequence_for_joltages()
                .map(|seq| seq.len())
                .unwrap_or(0)
        })
        .sum::<usize>()
}

fn main() {
    solutions::main_v1(part1, part2);
}

/// An individual indicator light, either on or off.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum IndicatorLight {
    /// `#`
    On,

    /// `.`
    Off,
}

impl IndicatorLight {
    /// Toggle the indicator light.
    fn toggle(&mut self) {
        *self = match self {
            IndicatorLight::On => IndicatorLight::Off,
            IndicatorLight::Off => IndicatorLight::On,
        };
    }
}

impl TryFrom<char> for IndicatorLight {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(IndicatorLight::On),
            '.' => Ok(IndicatorLight::Off),
            _ => Err(()),
        }
    }
}

impl Display for IndicatorLight {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IndicatorLight::On => write!(f, "#"),
            IndicatorLight::Off => write!(f, "."),
        }
    }
}

/// The state of all indicator lights on a machine.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct IndicatorLights(Vec<IndicatorLight>);

impl IndicatorLights {
    /// Get an all-off indicator lights vector of the given length.
    fn all_off(len: usize) -> Self {
        IndicatorLights(vec![IndicatorLight::Off; len])
    }

    /// Toggle the indicator light at the given index.
    fn toggle(&mut self, index: usize) {
        self.0[index].toggle();
    }
}

impl FromStr for IndicatorLights {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim().trim_start_matches('[').trim_end_matches(']');
        let lights = s.chars().map(TryFrom::try_from).try_collect()?;
        Ok(IndicatorLights(lights))
    }
}

impl Display for IndicatorLights {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[")?;
        for light in &self.0 {
            write!(f, "{}", light)?;
        }

        write!(f, "]")
    }
}

/// A button has two functions:
/// 1. It toggles the indicator lights at specific indices.
/// 2. It increases the joltage of that machine's numeric counter by 1.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Button(Vec<usize>);

impl Button {
    /// Press the button, toggling the indicator lights at the button's indices.
    fn press(&self, lights: &mut IndicatorLights) {
        for &index in &self.0 {
            lights.toggle(index);
        }
    }

    /// Whether this button increments the numeric `counter`.
    fn increments(&self, counter: usize) -> bool {
        self.0.contains(&counter)
    }
}

impl FromStr for Button {
    type Err = ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim_start_matches('(').trim_end_matches(')');
        let indices = s.split(',').map(str::parse).try_collect()?;
        Ok(Button(indices))
    }
}

impl Display for Button {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "(")?;
        for (i, index) in self.0.iter().enumerate() {
            if i > 0 {
                write!(f, ",")?;
            }

            write!(f, "{}", index)?;
        }

        write!(f, ")")
    }
}

/// All of a machine's buttons.
#[derive(Debug)]
struct Buttons(Vec<Button>);

impl FromStr for Buttons {
    type Err = ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let buttons = s.trim().split(' ').map(str::parse).try_collect()?;
        Ok(Buttons(buttons))
    }
}

impl Display for Buttons {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (i, button) in self.0.iter().enumerate() {
            if i > 0 {
                write!(f, " ")?;
            }

            write!(f, "{}", button)?;
        }

        Ok(())
    }
}

/// A machine's numeric joltage counters.
#[derive(Debug)]
struct Joltages(Vec<u8>);

impl FromStr for Joltages {
    type Err = ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim_start_matches('{').trim_end_matches('}');
        let joltages = s.split(',').map(str::parse).try_collect()?;
        Ok(Joltages(joltages))
    }
}

impl Display for Joltages {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{{")?;
        for (i, joltage) in self.0.iter().enumerate() {
            if i > 0 {
                write!(f, ",")?;
            }

            write!(f, "{}", joltage)?;
        }

        write!(f, "}}")
    }
}

/// A machine has indicator lights, buttons, and numeric joltage counters.
///
/// In part 1, the buttons toggle the indicator lights at their indices.
/// In part 2, the buttons increment the joltage of their index's numeric counter.
#[derive(Debug)]
struct Machine {
    /// The required state of the indicator lights to start the machine.
    required_indicator_lights: IndicatorLights,

    /// The buttons on the machine.
    buttons: Buttons,

    /// The required joltage values for each counter to start the machine.
    joltages_requirements: Joltages,
}

impl Machine {
    /// Find the shortest sequence of button presses that will leave the indicator lights in the required state.
    fn find_shortest_button_sequence_for_lights(&self) -> Option<Vec<Button>> {
        let graph = from_edges(|lights: &IndicatorLights| {
            let lights = lights.clone();
            self.buttons
                .0
                .iter()
                .enumerate()
                .map(move |(index, button)| {
                    let mut next = lights.clone();
                    button.press(&mut next);
                    (next, index)
                })
        });
        let target = &self.required_indicator_lights;
        let start = IndicatorLights::all_off(target.0.len());
        let (_, parents) = bfs_to(&graph, start, |lights| lights == target, |&index| index)?;
        let mut buttons: Vec<_> = parents
            .edges_to_root(target)
            .map(|&index| self.buttons.0[index].clone())
            .collect();
        buttons.reverse();
        trace!(machine = %self, buttons = %Buttons(buttons.clone()), "found button sequence");
        Some(buttons)
    }

    /// Find the shortest sequence of button presses that will set the joltage counters to their required values.
    fn find_shortest_button_sequence_for_joltages(&self) -> Option<Vec<Button>> {
        let optimizer = Optimize::new();

        // variables to count how many times button i was pressed
        let button_presses = (0..self.buttons.0.len())
            .map(|i| z3::ast::Int::new_const(i as u32))
            .collect_vec();

        // constraint: each button press count must be non-negative
        for press_count in &button_presses {
            optimizer.assert(&press_count.ge(0));
        }

        // constraint: the joltage level for each numeric counter must equal the sum of all button presses that
        // increment that counter
        for (joltage_i, &required_joltage) in self.joltages_requirements.0.iter().enumerate() {
            let joltage_level: z3::ast::Int = self
                .buttons
                .0
                .iter()
                .enumerate()
                .filter(|(_, button)| button.increments(joltage_i))
                .map(|(button_i, _)| &button_presses[button_i])
                .sum();

            optimizer.assert(&joltage_level.eq(required_joltage));
        }

        // Goal: minimize the total number of button presses
        let total_presses: z3::ast::Int = button_presses.iter().sum();
        optimizer.minimize(&total_presses);

        if optimizer.check(&[]) == z3::SatResult::Sat
            && let Some(model) = optimizer.get_model()
        {
            // Build the button sequence from the solution
            let mut sequence = Vec::new();
            for (button_i, press_count_var) in button_presses.iter().enumerate() {
                if let Some(press_count) = model.eval(press_count_var, true) {
                    let count = press_count.as_u64().unwrap() as usize;
                    sequence.extend(std::iter::repeat_n(self.buttons.0[button_i].clone(), count));
                }
            }

            trace!(machine = %self, ?sequence, "found solution");
            Some(sequence)
        } else {
            warn!(machine = %self, "no solution exists");
            None
        }
    }
}

impl FromStr for Machine {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let buttons_start = s.find('(').ok_or(())?;
        let joltages_start = s.find('{').ok_or(())?;

        let lights = &s[..buttons_start];
        let buttons = &s[buttons_start..joltages_start];
        let joltages = &s[joltages_start..];

        Ok(Machine {
            required_indicator_lights: lights.parse()?,
            buttons: buttons.parse().map_err(|_| ())?,
            joltages_requirements: joltages.parse().map_err(|_| ())?,
        })
    }
}

impl Display for Machine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} {} {}",
            self.required_indicator_lights, self.buttons, self.joltages_requirements
        )
    }
}

#[cfg(test)]
mod tests {
    use solutions::setup_tracing;

    use super::*;

    #[test]
    fn part1_example() {
        setup_tracing();
        let input = include_str!("../../data/examples/2025/10/1.txt");
        assert_eq!(7, part1(input));
    }

    #[test]
    fn part2_example() {
        let input = include_str!("../../data/examples/2025/10/1.txt");
        assert_eq!(33, part2(input));
    }
}
