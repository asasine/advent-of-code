use super::Direction;
use core::fmt::Display;

/// A step in a particular direction with a certain count.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Step {
    pub direction: Direction,
    pub count: usize,
}

impl Step {
    /// Turn the step's direction 90 degrees to the left.
    pub const fn turn_left(self) -> Self {
        Self {
            direction: self.direction.turn_left(),
            count: self.count,
        }
    }

    /// Turn the step's direction 90 degrees to the right.
    pub const fn turn_right(self) -> Self {
        Self {
            direction: self.direction.turn_right(),
            count: self.count,
        }
    }

    /// Reverse the direction of this step.
    pub const fn reverse(self) -> Self {
        Self {
            direction: self.direction.reverse(),
            count: self.count,
        }
    }

    /// Reverse the vertical component of the step's direction.
    pub const fn reverse_vertical(self) -> Self {
        Self {
            direction: self.direction.reverse_vertical(),
            count: self.count,
        }
    }

    /// Reverse the horizontal component of the step's direction.
    pub const fn reverse_horizontal(self) -> Self {
        Self {
            direction: self.direction.reverse_horizontal(),
            count: self.count,
        }
    }
}

impl Display for Step {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}{}", self.direction, self.count)
    }
}
