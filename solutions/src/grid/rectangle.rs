use core::{iter::Map, ops::RangeInclusive};
use itertools::{Itertools, Product};

use super::Coordinate;

/// A rectangle defined by two coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rectangle {
    pub a: Coordinate,
    pub b: Coordinate,
}

impl Rectangle {
    /// Construct a square rectangle with the given `top_left` corner and `size`.
    pub fn square(top_left: Coordinate, size: usize) -> Self {
        Self {
            a: top_left,
            b: Coordinate {
                x: top_left.x + size - 1,
                y: top_left.y + size - 1,
            },
        }
    }

    /// Check if a coordinate is within the rectangle.
    pub fn contains(&self, c: Coordinate) -> bool {
        c.x >= self.a.x && c.x <= self.b.x && c.y >= self.a.y && c.y <= self.b.y
    }

    /// The width of the rectangle.
    pub fn width(&self) -> usize {
        self.b.x.abs_diff(self.a.x) + 1
    }

    /// The height of the rectangle.
    pub fn height(&self) -> usize {
        self.b.y.abs_diff(self.a.y) + 1
    }

    /// The area of the rectangle.
    pub fn area(&self) -> usize {
        self.width() * self.height()
    }

    /// The top-left corner of the rectangle.
    pub fn top_left(&self) -> Coordinate {
        self.a
    }

    /// The top-right corner of the rectangle.
    pub fn top_right(&self) -> Coordinate {
        Coordinate {
            x: self.b.x,
            y: self.a.y,
        }
    }

    /// The bottom-right corner of the rectangle.
    pub fn bottom_right(&self) -> Coordinate {
        self.b
    }

    /// The bottom-left corner of the rectangle.
    pub fn bottom_left(&self) -> Coordinate {
        Coordinate {
            x: self.a.x,
            y: self.b.y,
        }
    }

    /// Returns the corners of the rectangle, starting from the top-left corner and proceeding clockwise.
    pub fn corners(&self) -> [Coordinate; 4] {
        [
            self.top_left(),
            self.top_right(),
            self.bottom_right(),
            self.bottom_left(),
        ]
    }

    /// Returns an iterator over the coordinates in this rectangle.
    pub fn grid_iter(&self) -> GridIter {
        GridIter::new(self)
    }
}

#[derive(Debug)]
pub struct GridIter {
    iter: Map<
        Product<RangeInclusive<usize>, RangeInclusive<usize>>,
        fn((usize, usize)) -> Coordinate,
    >,
}

impl GridIter {
    fn new(Rectangle { a, b }: &Rectangle) -> Self {
        let xs = a.x..=b.x;
        let ys = a.y..=b.y;
        Self {
            iter: xs
                .into_iter()
                .cartesian_product(ys)
                .map(|(x, y)| Coordinate { x, y }),
        }
    }
}

impl Iterator for GridIter {
    type Item = Coordinate;

    fn next(&mut self) -> Option<Self::Item> {
        self.iter.next()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn square() {
        let top_left = Coordinate { x: 1, y: 1 };
        let square = Rectangle::square(top_left, 3);
        assert_eq!(square.a, top_left);
        assert_eq!(square.b, Coordinate { x: 3, y: 3 });
    }

    #[test]
    fn contains() {
        let rect = Rectangle {
            a: Coordinate { x: 0, y: 0 },
            b: Coordinate { x: 2, y: 2 },
        };

        assert!(rect.contains(Coordinate { x: 0, y: 0 }));
        assert!(rect.contains(Coordinate { x: 2, y: 2 }));
        assert!(!rect.contains(Coordinate { x: 3, y: 3 }));
    }

    #[test]
    fn width() {
        let rect = Rectangle {
            a: Coordinate { x: 0, y: 0 },
            b: Coordinate { x: 2, y: 2 },
        };

        assert_eq!(rect.width(), 3);
    }

    #[test]
    fn height() {
        let rect = Rectangle {
            a: Coordinate { x: 0, y: 0 },
            b: Coordinate { x: 2, y: 2 },
        };

        assert_eq!(rect.height(), 3);
    }

    #[test]
    fn corners() {
        let rect = Rectangle {
            a: Coordinate { x: 0, y: 0 },
            b: Coordinate { x: 3, y: 3 },
        };

        let [tl, tr, br, bl] = rect.corners();
        assert_eq!(tl, rect.top_left());
        assert_eq!(tr, rect.top_right());
        assert_eq!(bl, rect.bottom_left());
        assert_eq!(br, rect.bottom_right());
    }

    #[test]
    fn grid_iter() {
        fn c(x: usize, y: usize) -> Coordinate {
            Coordinate { x, y }
        }

        let rect = Rectangle {
            a: c(1, 2),
            b: c(3, 4),
        };

        let actual: Vec<_> = rect.grid_iter().collect();
        let expected: Vec<_> = (1..=3)
            .flat_map(|x| (2..=4).map(move |y| Coordinate { x, y }))
            .collect();

        assert_eq!(expected, actual);
    }
}
