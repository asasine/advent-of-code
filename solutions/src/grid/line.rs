//! [`Line`] forms a line segment between two points in a 2D plane.

use super::Coordinate;

/// A line segment between two points in a 2D plane.
#[derive(Debug, Clone, Copy)]
pub struct Line(pub Coordinate, pub Coordinate);

impl Line {
    /// Returns the point where the interiors of the two line segments intersect.
    ///
    /// Endpoint touches and collinear segments return [`None`]. Coordinates are calculated
    /// using floating point and truncated to integers, so large coordinates may lose precision.
    pub fn intersects_at(&self, other: &Line) -> Option<Coordinate> {
        // calculate the intersection of the infinite lines
        fn signed_2d_tri_area(a: Coordinate, b: Coordinate, c: Coordinate) -> f64 {
            (a.x as f64 - c.x as f64) * (b.y as f64 - c.y as f64)
                - (a.y as f64 - c.y as f64) * (b.x as f64 - c.x as f64)
        }

        let a1 = signed_2d_tri_area(self.0, self.1, other.1);
        let a2 = signed_2d_tri_area(self.0, self.1, other.0);
        if a1 * a2 >= 0.0 {
            return None;
        }

        let a3 = signed_2d_tri_area(other.0, other.1, self.0);
        let a4 = a3 + a2 - a1;
        if a3 * a4 >= 0.0 {
            return None;
        }

        let t = a3 / (a3 - a4);
        let x = (self.0.x as f64 + t * (self.1.x as f64 - self.0.x as f64)) as usize;
        let y = (self.0.y as f64 + t * (self.1.y as f64 - self.0.y as f64)) as usize;
        let p = Coordinate { x, y };
        Some(p)
    }
}

impl From<Line> for (Coordinate, Coordinate) {
    fn from(line: Line) -> Self {
        (line.0, line.1)
    }
}

impl<'a> From<&'a Line> for (&'a Coordinate, &'a Coordinate) {
    fn from(line: &'a Line) -> (&'a Coordinate, &'a Coordinate) {
        (&line.0, &line.1)
    }
}

impl From<(Coordinate, Coordinate)> for Line {
    fn from((a, b): (Coordinate, Coordinate)) -> Self {
        Line(a, b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_intersection(a: Line, b: Line, expected: Option<Coordinate>) {
        for a in [a, Line(a.1, a.0)] {
            for b in [b, Line(b.1, b.0)] {
                assert_eq!(a.intersects_at(&b), expected, "{a:?}, {b:?}");
                assert_eq!(b.intersects_at(&a), expected, "{b:?}, {a:?}");
            }
        }
    }

    #[test]
    fn intersects_diagonal_segments_in_either_direction() {
        assert_intersection(
            Line(Coordinate { x: 2, y: 2 }, Coordinate { x: 10, y: 10 }),
            Line(Coordinate { x: 2, y: 10 }, Coordinate { x: 10, y: 2 }),
            Some(Coordinate { x: 6, y: 6 }),
        );
    }

    #[test]
    fn intersects_axis_aligned_segments_in_either_direction() {
        assert_intersection(
            Line(Coordinate { x: 2, y: 6 }, Coordinate { x: 10, y: 6 }),
            Line(Coordinate { x: 6, y: 2 }, Coordinate { x: 6, y: 10 }),
            Some(Coordinate { x: 6, y: 6 }),
        );
    }

    #[test]
    fn truncates_fractional_intersection_in_either_direction() {
        assert_intersection(
            Line(Coordinate { x: 2, y: 2 }, Coordinate { x: 9, y: 9 }),
            Line(Coordinate { x: 2, y: 9 }, Coordinate { x: 9, y: 2 }),
            Some(Coordinate { x: 5, y: 5 }),
        );
    }

    #[test]
    fn excludes_non_crossing_segments() {
        let a = Line(Coordinate { x: 2, y: 2 }, Coordinate { x: 10, y: 2 });
        for b in [
            Line(Coordinate { x: 2, y: 4 }, Coordinate { x: 10, y: 4 }),
            Line(Coordinate { x: 12, y: 0 }, Coordinate { x: 12, y: 4 }),
            Line(Coordinate { x: 10, y: 2 }, Coordinate { x: 10, y: 4 }),
            Line(Coordinate { x: 6, y: 2 }, Coordinate { x: 6, y: 4 }),
            Line(Coordinate { x: 6, y: 2 }, Coordinate { x: 12, y: 2 }),
            Line(Coordinate { x: 6, y: 2 }, Coordinate { x: 6, y: 2 }),
        ] {
            assert_intersection(a, b, None);
        }
    }
}
