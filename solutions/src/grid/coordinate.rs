use super::{Direction, Four, Rectangle, Step};
use core::fmt;
use thiserror::Error;

/// A coordinate on a 2D grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Coordinate {
    pub x: usize,
    pub y: usize,
}

impl Coordinate {
    /// Try and move a coordinate in a direction.
    ///
    /// Note that this assumes a coordinate system where the origin `(0, 0)` is at the top-left corner and `y` increases
    /// downwards.
    pub fn try_move(&self, other: Direction) -> Option<Self> {
        match other {
            Direction::Up => self.y.checked_sub(1).map(|y| Self { x: self.x, y }),
            Direction::Right => Some(Self {
                x: self.x + 1,
                y: self.y,
            }),
            Direction::Down => Some(Self {
                x: self.x,
                y: self.y + 1,
            }),
            Direction::Left => self.x.checked_sub(1).map(|x| Self { x, y: self.y }),
        }
    }

    /// Try and move a coordinate in a direction by a certain number of steps.
    ///
    /// Returns [`Ok`] if the coordinate can be moved the specified number of steps in the given
    /// direction, otherwise returns [`Err`] with the last valid coordinate.
    pub fn try_move_by(&self, Step { direction, count }: Step) -> Result<Self, TryMoveByError> {
        let mut current = *self;
        let (axis, increasing) = match direction {
            Direction::Up => (&mut current.y, false),
            Direction::Right => (&mut current.x, true),
            Direction::Down => (&mut current.y, true),
            Direction::Left => (&mut current.x, false),
        };

        let available = if increasing {
            usize::MAX - *axis
        } else {
            *axis
        };

        let distance = count.min(available);
        if increasing {
            *axis += distance;
        } else {
            *axis -= distance;
        }

        if count > available {
            return Err(TryMoveByError::OutOfBounds {
                last_valid: current,
                remaining_steps: count - available,
            });
        }

        Ok(current)
    }

    /// Try and move a coordinate in a direction, staying within the rectangle.
    pub fn try_move_within(&self, other: Direction, extents: Rectangle) -> Option<Self> {
        self.try_move(other)
            .and_then(|c| if extents.contains(c) { Some(c) } else { None })
    }

    /// Get the von Neumann neighborhood of a coordinate. The returned array starts with [`Direction::Up`] and goes clockwise.
    ///
    /// The von Neumann neighborhood is the four cells adjacent to a cell along the cardinal directions.
    ///
    /// See [`Direction`] for the directions.
    pub fn von_neumann(&self) -> Four<Option<Coordinate>> {
        Four {
            up: self.try_move(Direction::Up),
            right: self.try_move(Direction::Right),
            down: self.try_move(Direction::Down),
            left: self.try_move(Direction::Left),
        }
    }

    /// Get the von Neumann neighborhood of a coordinate, staying within the rectangle.
    /// The returned array starts with [`Direction::Up`] and goes clockwise.
    ///
    /// See [`Self::von_neumann`] for a version that does not stay within a rectangle.
    pub fn von_neumann_within(&self, extents: Rectangle) -> Four<Option<Coordinate>> {
        Four {
            up: self.try_move_within(Direction::Up, extents),
            right: self.try_move_within(Direction::Right, extents),
            down: self.try_move_within(Direction::Down, extents),
            left: self.try_move_within(Direction::Left, extents),
        }
    }

    /// Get the Moore neighborhood of a coordinate. The returned array starts with [`Direction::Up`] and goes clockwise.
    ///
    /// The Moore neighborhood is the eight cells adjacent to a cell along the cardinal and diagonal directions.
    pub fn moore(&self) -> [Option<Coordinate>; 8] {
        [
            self.try_move(Direction::Up),
            self.try_move(Direction::Up)
                .and_then(|c| c.try_move(Direction::Right)),
            self.try_move(Direction::Right),
            self.try_move(Direction::Right)
                .and_then(|c| c.try_move(Direction::Down)),
            self.try_move(Direction::Down),
            self.try_move(Direction::Down)
                .and_then(|c| c.try_move(Direction::Left)),
            self.try_move(Direction::Left),
            self.try_move(Direction::Left)
                .and_then(|c| c.try_move(Direction::Up)),
        ]
    }

    /// Get the Moore neighborhood of a coordinate, staying within the rectangle.
    /// The returned array starts with [`Direction::Up`] and goes clockwise.
    ///
    /// See [`Self::moore`] for a version that does not stay within a rectangle.
    pub fn moore_within(&self, extents: Rectangle) -> [Option<Coordinate>; 8] {
        [
            self.try_move_within(Direction::Up, extents),
            self.try_move_within(Direction::Up, extents)
                .and_then(|c| c.try_move_within(Direction::Right, extents)),
            self.try_move_within(Direction::Right, extents),
            self.try_move_within(Direction::Right, extents)
                .and_then(|c| c.try_move_within(Direction::Down, extents)),
            self.try_move_within(Direction::Down, extents),
            self.try_move_within(Direction::Down, extents)
                .and_then(|c| c.try_move_within(Direction::Left, extents)),
            self.try_move_within(Direction::Left, extents),
            self.try_move_within(Direction::Left, extents)
                .and_then(|c| c.try_move_within(Direction::Up, extents)),
        ]
    }

    /// The Manhattan distance between two coordinates.
    pub fn manhattan(&self, other: Coordinate) -> usize {
        (self.x as isize - other.x as isize).unsigned_abs()
            + (self.y as isize - other.y as isize).unsigned_abs()
    }

    /// Get a square of the given `size` with this coordinate as the top-left corner.
    pub fn square(&self, size: usize) -> Rectangle {
        Rectangle::square(*self, size)
    }
}

impl fmt::Display for Coordinate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

#[derive(Error, Debug, Clone, Copy, PartialEq, Eq)]
pub enum TryMoveByError {
    /// Attempted to move out of bounds, with the last valid coordinate and the remaining number of
    /// steps remaining after reaching the last valid coordinate.
    #[error(
        "Attempted to move out of bounds: last valid coordinate {last_valid}, remaining steps {remaining_steps}"
    )]
    OutOfBounds {
        /// The last valid coordinate before going out of bounds.
        last_valid: Coordinate,

        /// The number of steps remaining after reaching the last valid coordinate.
        remaining_steps: usize,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn try_move() {
        let c = Coordinate { x: 0, y: 0 };

        assert_eq!(c.try_move(Direction::Up), None);
        assert_eq!(
            c.try_move(Direction::Right),
            Some(Coordinate { x: 1, y: 0 })
        );
        assert_eq!(c.try_move(Direction::Down), Some(Coordinate { x: 0, y: 1 }));
        assert_eq!(c.try_move(Direction::Left), None);
    }

    #[test]
    fn try_move_by() {
        let c = Coordinate { x: 1, y: 1 };
        for direction in Direction::ALL {
            assert_eq!(
                c.try_move_by(Step {
                    direction,
                    count: 1
                })
                .unwrap(),
                c.try_move(direction).unwrap()
            );
        }

        assert_eq!(
            c.try_move_by(Step {
                direction: Direction::Up,
                count: 2
            }),
            Err(TryMoveByError::OutOfBounds {
                last_valid: Coordinate { x: 1, y: 0 },
                remaining_steps: 1
            })
        );

        assert_eq!(
            c.try_move_by(Step {
                direction: Direction::Right,
                count: 2
            }),
            Ok(Coordinate { x: 3, y: 1 })
        );
        assert_eq!(
            c.try_move_by(Step {
                direction: Direction::Down,
                count: 2
            }),
            Ok(Coordinate { x: 1, y: 3 })
        );

        assert_eq!(
            c.try_move_by(Step {
                direction: Direction::Left,
                count: 3
            }),
            Err(TryMoveByError::OutOfBounds {
                last_valid: Coordinate { x: 0, y: 1 },
                remaining_steps: 2
            })
        );
    }

    #[test]
    fn try_move_within() {
        let rect = Rectangle {
            a: Coordinate { x: 0, y: 0 },
            b: Coordinate { x: 2, y: 2 },
        };

        let c = Coordinate { x: 2, y: 2 };
        assert_eq!(
            c.try_move_within(Direction::Up, rect),
            Some(Coordinate { x: 2, y: 1 })
        );
        assert_eq!(c.try_move_within(Direction::Right, rect), None);
        assert_eq!(c.try_move_within(Direction::Down, rect), None);
        assert_eq!(
            c.try_move_within(Direction::Left, rect),
            Some(Coordinate { x: 1, y: 2 })
        );
    }

    #[test]
    fn von_neumann() {
        let c = Coordinate { x: 1, y: 1 };

        let neighbors = c.von_neumann();
        assert_eq!(
            neighbors,
            Four {
                up: Some(Coordinate { x: 1, y: 0 }),
                right: Some(Coordinate { x: 2, y: 1 }),
                down: Some(Coordinate { x: 1, y: 2 }),
                left: Some(Coordinate { x: 0, y: 1 }),
            }
        );
    }

    #[test]
    fn von_neumann_within() {
        let rect = Rectangle {
            a: Coordinate { x: 0, y: 0 },
            b: Coordinate { x: 2, y: 2 },
        };

        let c = Coordinate { x: 2, y: 2 };
        let neighbors = c.von_neumann_within(rect);
        assert_eq!(
            neighbors,
            Four {
                up: Some(Coordinate { x: 2, y: 1 }),
                right: None,
                down: None,
                left: Some(Coordinate { x: 1, y: 2 }),
            }
        );
    }

    #[test]
    fn moore() {
        let c = Coordinate { x: 1, y: 1 };

        let neighbors = c.moore();
        assert_eq!(neighbors[0], Some(Coordinate { x: 1, y: 0 }));
        assert_eq!(neighbors[1], Some(Coordinate { x: 2, y: 0 }));
        assert_eq!(neighbors[2], Some(Coordinate { x: 2, y: 1 }));
        assert_eq!(neighbors[3], Some(Coordinate { x: 2, y: 2 }));
        assert_eq!(neighbors[4], Some(Coordinate { x: 1, y: 2 }));
        assert_eq!(neighbors[5], Some(Coordinate { x: 0, y: 2 }));
        assert_eq!(neighbors[6], Some(Coordinate { x: 0, y: 1 }));
        assert_eq!(neighbors[7], Some(Coordinate { x: 0, y: 0 }));
    }

    #[test]
    fn moore_within() {
        let rect = Rectangle {
            a: Coordinate { x: 0, y: 0 },
            b: Coordinate { x: 2, y: 2 },
        };

        let c = Coordinate { x: 2, y: 2 };
        let neighbors = c.moore_within(rect);
        assert_eq!(neighbors[0], Some(Coordinate { x: 2, y: 1 }));
        assert_eq!(neighbors[1], None);
        assert_eq!(neighbors[2], None);
        assert_eq!(neighbors[3], None);
        assert_eq!(neighbors[4], None);
        assert_eq!(neighbors[5], None);
        assert_eq!(neighbors[6], Some(Coordinate { x: 1, y: 2 }));
        assert_eq!(neighbors[7], Some(Coordinate { x: 1, y: 1 }));
    }

    #[test]
    fn manhattan() {
        let c1 = Coordinate { x: 0, y: 0 };
        let c2 = Coordinate { x: 3, y: 4 };

        assert_eq!(c1.manhattan(c2), 7);
        assert_eq!(c2.manhattan(c1), 7);
    }

    #[test]
    fn square() {
        let top_left = Coordinate { x: 1, y: 1 };
        let square = top_left.square(3);
        assert_eq!(square.a, top_left);
        assert_eq!(square.b, Coordinate { x: 3, y: 3 });
    }
}
