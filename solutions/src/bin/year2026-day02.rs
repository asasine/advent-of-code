//! Day 2: Fulminating Farmland
//!
//! https://adventofcode.com/2026/day/2

use itertools::Itertools;
use tracing::instrument;

#[instrument(skip(input), level = "debug")]
fn part1(input: &str) -> usize {
    total_distance(waypoints(input))
}

#[instrument(skip(input), level = "debug")]
fn part2(input: &str) -> usize {
    // rearrange the waypoints to maximize the total distance
    // starting at Red, the maximum distance is achieved by visiting all Reds (6), then all Violets (5), then all Blues (4), etc...
    // aka sort in reverse order but start with Red
    let waypoints = waypoints(input).sorted_by_key(|&w| match w {
        Waypoint::Red => 0,
        Waypoint::Violet => 1,
        Waypoint::Blue => 2,
        Waypoint::Green => 3,
        Waypoint::Yellow => 4,
        Waypoint::Orange => 5,
    });

    total_distance(waypoints)
}

fn main() {
    solutions::main_v1(part1, part2);
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

/// Parse the input string into an iterator of [`Waypoint`]s.
fn waypoints(input: &str) -> impl Iterator<Item = Waypoint> {
    input.chars().filter_map(|c| c.try_into().ok())
}

/// Total distance traveled by the robot along the given `waypoints`.
fn total_distance(waypoints: impl Iterator<Item = Waypoint>) -> usize {
    waypoints
        .fold((Waypoint::Red, 0), |(current, sum), waypoint| {
            (waypoint, sum + current.distance_to(waypoint))
        })
        .1
}

impl Waypoint {
    /// The distance to the `other` waypoint.
    ///
    /// This calculates the distance going forward, wrapping around from [`Self::Violet`] to [`Self::Red`].
    ///
    /// # Examples
    /// ```
    /// # use solutions::year2026_day02::Waypoint;
    /// let red = Waypoint::Red;
    /// let blue = Waypoint::Blue;
    /// assert_eq!(red.distance_to(blue), 4);
    /// assert_eq!(blue.distance_to(red), 2);
    /// ```
    fn distance_to(&self, other: Waypoint) -> usize {
        let self_index: usize = (*self).into();
        let other_index: usize = other.into();
        if other_index > self_index {
            other_index - self_index
        } else {
            6 - self_index + other_index
        }
    }
}

impl TryFrom<char> for Waypoint {
    type Error = char;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Waypoint::Red),
            'o' => Ok(Waypoint::Orange),
            'y' => Ok(Waypoint::Yellow),
            'g' => Ok(Waypoint::Green),
            'b' => Ok(Waypoint::Blue),
            'v' => Ok(Waypoint::Violet),
            value => Err(value),
        }
    }
}

impl From<Waypoint> for usize {
    fn from(waypoint: Waypoint) -> Self {
        match waypoint {
            Waypoint::Red => 0,
            Waypoint::Orange => 1,
            Waypoint::Yellow => 2,
            Waypoint::Green => 3,
            Waypoint::Blue => 4,
            Waypoint::Violet => 5,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(11, part1(include_str!("../../data/examples/2026/02/1.txt")));
        assert_eq!(30, part1(include_str!("../../data/examples/2026/02/2.txt")));
        assert_eq!(35, part1(include_str!("../../data/examples/2026/02/3.txt")));
    }

    #[test]
    fn part2_example() {
        assert_eq!(32, part2(include_str!("../../data/examples/2026/02/4.txt")));
        assert_eq!(33, part2(include_str!("../../data/examples/2026/02/5.txt")));
        assert_eq!(55, part2(include_str!("../../data/examples/2026/02/6.txt")));
        assert_eq!(
            103,
            part2(include_str!("../../data/examples/2026/02/7.txt"))
        );
    }
}
