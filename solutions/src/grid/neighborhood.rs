/// The 4-neighborhood or von Neumann neighborhood.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Four<T> {
    pub up: T,
    pub right: T,
    pub down: T,
    pub left: T,
}

impl<T> Four<T> {
    /// Create an instance from an array of clockwise items, starting from [`Self::up`].
    pub fn from_clockwise([up, right, down, left]: [T; 4]) -> Self {
        Self {
            up,
            right,
            down,
            left,
        }
    }

    /// Convert into an array of four items, starting with [`Self::up`] and going clockwise.
    pub fn into_clockwise(self) -> [T; 4] {
        [self.up, self.right, self.down, self.left]
    }

    /// Return a new [`FourNeighbors`] with each item mapped to a new item according to `f`.
    pub fn map<F, U>(self, f: F) -> Four<U>
    where
        F: FnMut(T) -> U,
    {
        self.into_clockwise().map(f).into()
    }

    /// Makes a new [`Four`] of tuples with another [`Four`].
    pub fn zip<U>(self, other: Four<U>) -> Four<(T, U)> {
        Four {
            up: (self.up, other.up),
            right: (self.right, other.right),
            down: (self.down, other.down),
            left: (self.left, other.left),
        }
    }
}

impl<T, U> Four<(T, U)> {
    /// Makes a 2-tuple of [`Four`] from a [`Four`] of a 2-tuple.
    pub fn unzip(self) -> (Four<T>, Four<U>) {
        (
            Four {
                up: self.up.0,
                right: self.right.0,
                down: self.down.0,
                left: self.left.0,
            },
            Four {
                up: self.up.1,
                right: self.right.1,
                down: self.down.1,
                left: self.left.1,
            },
        )
    }
}

impl<T> From<[T; 4]> for Four<T> {
    /// Create an instance from an array of clockwise items, starting from [`Four::up`].
    fn from(value: [T; 4]) -> Self {
        Self::from_clockwise(value)
    }
}

impl<T> IntoIterator for Four<T> {
    type Item = T;
    type IntoIter = <[T; 4] as IntoIterator>::IntoIter;
    /// Convert into a consuming iterator that returns items in clockwise order.
    fn into_iter(self) -> Self::IntoIter {
        self.into_clockwise().into_iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map() {
        assert_eq!(
            Four {
                up: 0,
                right: 1,
                down: 2,
                left: 3,
            }
            .map(|i| i + 10),
            Four {
                up: 10,
                right: 11,
                down: 12,
                left: 13,
            }
        );
    }
}
