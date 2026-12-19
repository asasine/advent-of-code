//! A [`Grid`] of things.

use super::{Coordinate, Rectangle};
use core::{
    fmt::{self, Debug, Display},
    str::FromStr,
};

/// A grid of cells.
///
/// A grid can be created by hand or parsed from a string.
///
/// # Examples
/// ## Parsing from a string
///
/// Parsing a grid of cells from a string utilizes the [`TryFrom<char>`] trait to convert characters into cells.
/// ```
/// # use solutions::grid::{Coordinate, Grid};
/// // Each `.` represents an empty cell and each `*` represents an obstacle.
/// let s = r#"..*.
/// .*..
/// *..."#;
///
/// #[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// enum Cell {
///     Empty,
///     Obstacle,
/// }
///
/// impl TryFrom<char> for Cell {
///     type Error = char;
///     fn try_from(value: char) -> Result<Self, Self::Error> {
///         match value {
///             '.' => Ok(Cell::Empty),
///             '*' => Ok(Cell::Obstacle),
///             unknown => Err(unknown),
///         }
///     }
/// }
///
/// let grid: Grid<Cell> = s.parse().unwrap();
/// assert_eq!(Some(&Cell::Empty), grid.get(Coordinate { x: 0, y: 0 }));
/// assert_eq!(Some(&Cell::Obstacle), grid.get(Coordinate { x: 0, y: 2 }));
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Grid<T> {
    /// The cells in the grid.
    cells: Vec<Vec<T>>,

    /// The extent of the grid.
    extent: Rectangle,
}

impl<T> FromStr for Grid<T>
where
    T: TryFrom<char>,
{
    type Err = T::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let cells: Vec<Vec<T>> = s
            .lines()
            .map(|line| {
                line.chars()
                    .map(|c| T::try_from(c))
                    .collect::<Result<Vec<T>, _>>()
            })
            .collect::<Result<Vec<_>, _>>()?;

        Ok(Self::new(cells))
    }
}

impl<T> Grid<T> {
    /// Create a new grid from a vector of cells.
    pub fn new(cells: Vec<Vec<T>>) -> Self {
        let extent = Rectangle {
            a: Coordinate { x: 0, y: 0 },
            b: Coordinate {
                x: cells[0].len() - 1,
                y: cells.len() - 1,
            },
        };

        Self { cells, extent }
    }

    /// Get a reference to the cell at the given coordinate, or [`None`] if the coordinate is out of bounds.
    pub fn get(&self, c: Coordinate) -> Option<&T> {
        self.cells.get(c.y).and_then(|row| row.get(c.x))
    }

    /// Get a mutable reference to the cell at the given coordinate, or [`None`] if the coordinate is out of bounds.
    pub fn get_mut(&mut self, c: Coordinate) -> Option<&mut T> {
        self.cells.get_mut(c.y).and_then(|row| row.get_mut(c.x))
    }

    /// Get the inclusive extent of this grid.
    pub fn extent(&self) -> Rectangle {
        self.extent
    }

    /// Consume the grid and return its cells.
    pub fn into_cells(self) -> Vec<Vec<T>> {
        self.cells
    }

    /// Enumerate the cells in the grid.
    pub fn enumerate(&self) -> impl Iterator<Item = (Coordinate, &T)> {
        enumerate(&self.cells)
    }

    /// Enumerate the mutable cells in the grid.
    pub fn enumerate_mut(&mut self) -> impl Iterator<Item = (Coordinate, &mut T)> {
        enumerate(&mut self.cells)
    }

    /// Enumerate over the cells for the in-bound `coordinates` of the given iterator.
    pub fn enumerate_over<I>(&self, coordinates: I) -> EnumerateOver<'_, T, I::IntoIter>
    where
        I: IntoIterator<Item = Coordinate>,
    {
        EnumerateOver {
            grid: self,
            coordinates: coordinates.into_iter(),
        }
    }
}

fn enumerate<Row: IntoIterator>(
    rows: impl IntoIterator<Item = Row>,
) -> impl Iterator<Item = (Coordinate, Row::Item)> {
    rows.into_iter().enumerate().flat_map(|(y, row)| {
        row.into_iter()
            .enumerate()
            .map(move |(x, cell)| (Coordinate { x, y }, cell))
    })
}

impl<T: Display> Display for Grid<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        for row in &self.cells {
            for cell in row {
                write!(f, "{}", cell)?;
            }
            writeln!(f)?;
        }

        Ok(())
    }
}

/// Iterates over the requested coordinates and their in-bounds grid cells.
///
/// See [`Grid::enumerate_over`]
pub struct EnumerateOver<'g, T, I> {
    grid: &'g Grid<T>,
    coordinates: I,
}

impl<T, I: Debug> Debug for EnumerateOver<'_, T, I> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EnumerateOver")
            .field("coordinates", &self.coordinates)
            .finish_non_exhaustive()
    }
}

impl<'g, T, I: Iterator<Item = Coordinate>> Iterator for EnumerateOver<'g, T, I> {
    type Item = (Coordinate, &'g T);

    fn next(&mut self) -> Option<Self::Item> {
        let grid = self.grid;
        self.coordinates.find_map(|c| grid.get(c).map(|t| (c, t)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Returns a 3x3 grid of integers in row-major order.
    fn grid() -> Grid<i32> {
        let cells = vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]];
        Grid::new(cells)
    }

    #[test]
    fn get() {
        let grid = grid();

        assert_eq!(grid.get(Coordinate { x: 0, y: 0 }), Some(&1));
        assert_eq!(grid.get(Coordinate { x: 2, y: 2 }), Some(&9));
        assert_eq!(grid.get(Coordinate { x: 3, y: 3 }), None);
    }

    #[test]
    fn get_mut() {
        let mut grid = grid();
        assert_eq!(grid.get_mut(Coordinate { x: 0, y: 0 }), Some(&mut 1));
        assert_eq!(grid.get_mut(Coordinate { x: 2, y: 2 }), Some(&mut 9));
        assert_eq!(grid.get_mut(Coordinate { x: 3, y: 3 }), None);

        *grid.get_mut(Coordinate { x: 0, y: 0 }).unwrap() = 10;
        assert_eq!(grid.get(Coordinate { x: 0, y: 0 }), Some(&10));
    }

    #[test]
    fn extent() {
        let grid = grid();

        assert_eq!(
            grid.extent(),
            Rectangle {
                a: Coordinate { x: 0, y: 0 },
                b: Coordinate { x: 2, y: 2 },
            }
        );
    }

    #[test]
    fn into_cells() {
        let grid = grid();
        assert_eq!(
            grid.into_cells(),
            vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]]
        );
    }

    #[test]
    fn enumerate() {
        let grid = grid();

        let mut iter = grid.enumerate();
        assert_eq!(iter.next(), Some((Coordinate { x: 0, y: 0 }, &1)));
        assert_eq!(iter.next(), Some((Coordinate { x: 1, y: 0 }, &2)));
        assert_eq!(iter.next(), Some((Coordinate { x: 2, y: 0 }, &3)));
        assert_eq!(iter.next(), Some((Coordinate { x: 0, y: 1 }, &4)));
        assert_eq!(iter.next(), Some((Coordinate { x: 1, y: 1 }, &5)));
        assert_eq!(iter.next(), Some((Coordinate { x: 2, y: 1 }, &6)));
        assert_eq!(iter.next(), Some((Coordinate { x: 0, y: 2 }, &7)));
        assert_eq!(iter.next(), Some((Coordinate { x: 1, y: 2 }, &8)));
        assert_eq!(iter.next(), Some((Coordinate { x: 2, y: 2 }, &9)));
        assert_eq!(iter.next(), None);
        assert_eq!(iter.next(), None); // fused
    }

    #[test]
    fn enumerate_mut() {
        let mut grid = grid();

        let mut iter = grid.enumerate_mut();
        let next = iter.next();
        assert_eq!(next, Some((Coordinate { x: 0, y: 0 }, &mut 1)));
        *next.unwrap().1 *= 10;

        assert_eq!(iter.next(), Some((Coordinate { x: 1, y: 0 }, &mut 2)));
        assert_eq!(iter.next(), Some((Coordinate { x: 2, y: 0 }, &mut 3)));
        assert_eq!(iter.next(), Some((Coordinate { x: 0, y: 1 }, &mut 4)));
        assert_eq!(iter.next(), Some((Coordinate { x: 1, y: 1 }, &mut 5)));
        assert_eq!(iter.next(), Some((Coordinate { x: 2, y: 1 }, &mut 6)));
        assert_eq!(iter.next(), Some((Coordinate { x: 0, y: 2 }, &mut 7)));
        assert_eq!(iter.next(), Some((Coordinate { x: 1, y: 2 }, &mut 8)));
        assert_eq!(iter.next(), Some((Coordinate { x: 2, y: 2 }, &mut 9)));
        assert_eq!(iter.next(), None);
        assert_eq!(iter.next(), None); // fused

        drop(iter); // to release the mutable borrow

        let mut iter = grid.enumerate();
        assert_eq!(
            iter.next(),
            Some((Coordinate { x: 0, y: 0 }, &10)),
            "First cell should have been modified"
        );
    }

    #[test]
    fn from_str() {
        let grid = Grid::<char>::from_str(
            r#"ABC
DEF
GHI"#,
        )
        .unwrap();

        assert_eq!(grid.get(Coordinate { x: 0, y: 0 }), Some(&'A'));
        assert_eq!(grid.get(Coordinate { x: 2, y: 2 }), Some(&'I'));
        assert_eq!(grid.get(Coordinate { x: 3, y: 3 }), None);
    }

    struct Number;
    impl TryFrom<char> for Number {
        type Error = char;
        fn try_from(c: char) -> Result<Self, Self::Error> {
            match c {
                '0'..='9' => Ok(Number),
                _ => Err(c),
            }
        }
    }

    #[test]
    fn from_str_error() {
        let grid = Grid::<Number>::from_str("123ABC");
        match grid {
            Ok(_) => panic!("Expected error"),
            Err('A') => {}
            Err(c) => panic!("Expected error with 'A', got '{}'", c),
        }
    }

    #[test]
    fn enumerate_over() {
        let grid = grid();

        let coords = vec![
            Coordinate { x: 0, y: 0 },
            Coordinate { x: 1, y: 1 },
            Coordinate { x: 2, y: 2 },
            Coordinate { x: 3, y: 3 }, // out of bounds
        ];

        let mut iter = grid.enumerate_over(coords);
        assert_eq!(iter.next(), Some((Coordinate { x: 0, y: 0 }, &1)));
        assert_eq!(iter.next(), Some((Coordinate { x: 1, y: 1 }, &5)));
        assert_eq!(iter.next(), Some((Coordinate { x: 2, y: 2 }, &9)));
        assert_eq!(iter.next(), None);
    }
}
