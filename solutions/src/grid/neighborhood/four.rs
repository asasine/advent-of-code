use super::super::Direction;
use core::ops::{Index, IndexMut, Residual, Try};

/// The 4-neighborhood or von Neumann neighborhood, indexed by [`Direction`].
///
/// Use [`Self::index`] or [`Self::index_mut`] to get or set values using a [`Direction`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Four<T> {
    /// The value for [`Direction::Up`].
    pub up: T,

    /// The value for [`Direction::Right`].
    pub right: T,

    /// The value for [`Direction::Down`].
    pub down: T,

    /// The value for [`Direction::Left`].
    pub left: T,
}

impl<T> Four<T> {
    /// Create a value for each direction, in clockwise order starting with up.
    /// `f` will be called exactly four times, once per [`Direction`].
    ///
    /// If your function is fallible, combine with [`transpose`](Self::transpose)
    /// to get the output or first residual.
    /// ```rust
    /// # use solutions::grid::{Direction, Four};
    /// fn f(d: Direction) -> Option<Direction> {
    ///     // any function
    ///     Some(d)
    /// }
    ///
    /// let four = Four::from_fn(f).transpose();
    /// assert_eq!(four, Some(Four {
    ///     up: Direction::Up,
    ///     right: Direction::Right,
    ///     down: Direction::Down,
    ///     left: Direction::Left,
    /// }));
    /// ```
    pub fn from_fn(f: impl FnMut(Direction) -> T) -> Self {
        Direction::ALL.map(f).into()
    }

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
        let Self {
            up,
            right,
            down,
            left,
        } = self;

        [up, right, down, left]
    }

    /// Return a new [`Four`] with each item mapped to a new item according to `f`.
    pub fn map<F, U>(self, mut f: F) -> Four<U>
    where
        F: FnMut(T) -> U,
    {
        Four {
            up: f(self.up),
            right: f(self.right),
            down: f(self.down),
            left: f(self.left),
        }
    }

    /// Apply a fallible function `f` to every item, propagating the first residual
    /// result. If no call propagates, it collects the outputs into a [`Four`].
    ///
    /// Use this if you have function that returns [`Option<T>`] or [`Result<T, E>`].
    /// See the [examples](#examples) for more.
    ///
    /// [`Option`], [`Result`], and [`ControlFlow`](core::ops::ControlFlow) are
    /// examples of [`Try`] types. A [`Try`] value yields either an [output](Try::Output)
    /// or a [residual](Try::Residual) that the `?` operator propagates. [`Residual::TryType`]
    /// determines the return type from that new output type and the original residual
    /// type.
    ///
    /// # Examples
    /// [`Four`] can be used to fallibly map from [`Four<T>`] into [`Result<Four<U>, E>`]
    /// if all items return [`Ok`], or [`Err`] if any item returns [`Err`].
    /// ```rust
    /// # use solutions::grid::Four;
    /// let strings = Four {
    ///     up: "1",
    ///     right: "2",
    ///     down: "3",
    ///     left: "4",
    /// };
    ///
    /// let numbers: Result<Four<u32>, _> = strings.try_map(|s| s.parse());
    ///
    /// assert_eq!(numbers, Ok(Four {
    ///     up: 1,
    ///     right: 2,
    ///     down: 3,
    ///     left: 4,
    /// }));
    ///
    /// let bad_strings = Four {
    ///     up: "1",
    ///     right: "2",
    ///     down: "uh oh",
    ///     left: "4",
    /// };
    ///
    /// let nan: Result<Four<u32>, _> = bad_strings.try_map(|s| s.parse());
    /// assert!(nan.is_err())
    /// ```
    pub fn try_map<R, F>(self, mut f: F) -> <R::Residual as Residual<Four<R::Output>>>::TryType
    where
        R: Try,
        R::Residual: Residual<Four<R::Output>>,
        F: FnMut(T) -> R,
    {
        Try::from_output(Four {
            up: f(self.up)?,
            right: f(self.right)?,
            down: f(self.down)?,
            left: f(self.left)?,
        })
    }

    /// Makes a new [`Four`] of tuples with another [`Four`].
    pub fn zip<U>(self, other: Four<U>) -> Four<(T, U)> {
        self.zip_with(other, |a, b| (a, b))
    }

    /// Return a new [`Four<R>`] by applying `f` to every element of `self` and `other`.
    pub fn zip_with<F, U, R>(self, other: Four<U>, mut f: F) -> Four<R>
    where
        F: FnMut(T, U) -> R,
    {
        Four {
            up: f(self.up, other.up),
            right: f(self.right, other.right),
            down: f(self.down, other.down),
            left: f(self.left, other.left),
        }
    }

    /// Convert from a reference to an owned instance of references [`Four<&T>`].
    pub fn as_ref(&self) -> Four<&T> {
        Four {
            up: &self.up,
            right: &self.right,
            down: &self.down,
            left: &self.left,
        }
    }

    /// Converts from a mutable reference to an instance into an owned instance
    /// of mutable references [`Four<&mut T>`].
    pub fn as_mut(&mut self) -> Four<&mut T> {
        Four {
            up: &mut self.up,
            right: &mut self.right,
            down: &mut self.down,
            left: &mut self.left,
        }
    }

    /// Include each item's [`Direction`] in a tuple alongside `T`.
    pub fn with_directions(self) -> Four<(Direction, T)> {
        use Direction::*;
        Four {
            up: (Up, self.up),
            right: (Right, self.right),
            down: (Down, self.down),
            left: (Left, self.left),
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

impl<T> Four<Option<T>> {
    /// Returns a new [`Four<Option<T>>`] with every [`Some`] item that `predicate`
    /// returns `false` set to [`None`]
    pub fn filter_each<P>(self, mut predicate: P) -> Self
    where
        P: FnMut(&T) -> bool,
    {
        self.map(|item| item.filter(&mut predicate))
    }

    /// Create a [`Four<Option<T>>`] from an iterator of `(Direction, T)` tuples.
    ///
    /// As opposed to [`Self::from_iter`], this version keeps the first item for
    /// a given [`Direction`]. A [`Direction`] not present is set to [`None`].
    pub fn from_iter_first<I: IntoIterator<Item = (Direction, T)>>(iter: I) -> Self {
        let mut four = Self::default();
        for (direction, t) in iter {
            four[direction].get_or_insert(t);
        }

        four
    }
}

impl<R> Four<R>
where
    R: Try,
{
    /// Transpose a [`Four`] of [`Try`] values into a [`Try`] value containing a [`Four`].
    ///
    /// Use this if you have a [`Four<Option<T>>`] or [`Four<Result<T, E>>`]. See
    /// the [examples](#examples) for more.
    ///
    /// [`Option`], [`Result`], and [`ControlFlow`](core::ops::ControlFlow) are
    /// examples of [`Try`] types. A [`Try`] value yields either an [output](Try::Output)
    /// or a [residual](Try::Residual) that the `?` operator propagates.
    ///
    /// This method visits fields in clockwise order, starting at [`Self::up`],
    /// and propagates the first residual. If no field short-circuits, it collects
    /// the outputs into a [`Four`]. [`Residual::TryType`] determines the return
    /// type from that new output type and the original residual type.
    ///
    /// # Examples
    /// [`Four`] can be used to transpose from [`Four<Option<T>>`] into [`Option<Four<T>>`]
    /// if all items are [`Some`], or [`None`] if any item is [`None`].
    /// ```rust
    /// # use solutions::grid::Four;
    /// let four = Four {
    ///     up: Some(1),
    ///     right: Some(2),
    ///     down: Some(3),
    ///     left: Some(4),
    /// };
    ///
    /// assert_eq!(four.transpose(), Some(Four {
    ///     up: 1,
    ///     right: 2,
    ///     down: 3,
    ///     left: 4,
    /// }));
    /// ```
    ///
    /// It also works with [`Four<Result<T, E>>`].
    /// ```rust
    /// # use solutions::grid::Four;
    /// let four = Four {
    ///     up: Ok(1),
    ///     right: Ok(2),
    ///     down: Err("uh oh"),
    ///     left: Ok(4),
    /// };
    ///
    /// assert_eq!(four.transpose(), Err("uh oh"));
    /// ```
    pub fn transpose(self) -> <R::Residual as Residual<Four<R::Output>>>::TryType
    where
        R::Residual: Residual<Four<R::Output>>,
    {
        self.try_map(core::convert::identity)
    }

    /// Applies `f` to each field's [`Try::Output`]. If a field yields a residual,
    /// propagates it to the corresponding field without calling `f`.
    ///
    /// # Examples
    /// ```rust
    /// # use solutions::grid::Four;
    /// fn sq_then_to_string(x: u32) -> Result<String, &'static str> {
    ///     x.checked_mul(x).map(|sq| sq.to_string()).ok_or("overflowed")
    /// }
    ///
    /// let numbers = Four {
    ///     up: Ok(1),
    ///     right: Ok(2),
    ///     down: Ok(1_000_000),
    ///     left: Err("not a number"),
    /// };
    ///
    /// assert_eq!(numbers.and_then_each(sq_then_to_string), Four {
    ///     up: Ok("1".to_string()),
    ///     right: Ok("4".to_string()),
    ///     down: Err("overflowed"),
    ///     left: Err("not a number"),
    /// });
    /// ```
    pub fn and_then_each<S>(self, mut f: impl FnMut(R::Output) -> S) -> Four<S>
    where
        S: Try<Residual = R::Residual>,
    {
        self.map(|item| f(item?))
    }
}

impl<T> From<[T; 4]> for Four<T> {
    /// Create an instance from an array of clockwise items, starting from [`Four::up`].
    fn from(value: [T; 4]) -> Self {
        Self::from_clockwise(value)
    }
}

impl<T> Index<Direction> for Four<T> {
    type Output = T;

    fn index(&self, direction: Direction) -> &T {
        match direction {
            Direction::Up => &self.up,
            Direction::Right => &self.right,
            Direction::Down => &self.down,
            Direction::Left => &self.left,
        }
    }
}

impl<T> IndexMut<Direction> for Four<T> {
    fn index_mut(&mut self, direction: Direction) -> &mut T {
        match direction {
            Direction::Up => &mut self.up,
            Direction::Right => &mut self.right,
            Direction::Down => &mut self.down,
            Direction::Left => &mut self.left,
        }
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

impl<T> FromIterator<(Direction, T)> for Four<Option<T>> {
    /// Create a [`Four<Option<T>>`] from an iterator of `(Direction, T)` tuples.
    ///
    /// The result has [`Some`] for the last [`Direction`] seen in `iter`,
    /// and [`None`] if a particular direction was not seen.
    fn from_iter<I: IntoIterator<Item = (Direction, T)>>(iter: I) -> Self {
        let mut four = Four::default();
        four.extend(iter);
        four
    }
}

impl<T> Extend<(Direction, T)> for Four<Option<T>> {
    /// Assign [`Some`] for the last [`Direction`] seen in `iter`. All other fields
    /// are left untouched.
    fn extend<I: IntoIterator<Item = (Direction, T)>>(&mut self, iter: I) {
        for (direction, t) in iter {
            self[direction] = Some(t);
        }
    }
}
