//! Allocation-free encoding and decoding of mixed-radix values after setup.

/// A tuple of digits encoded in one integer.
///
/// Interpret this value using the same [`MixedRadix`] that encoded it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Value(usize);

impl From<Value> for usize {
    fn from(value: Value) -> Self {
        value.0
    }
}

struct Place {
    radix: usize,
    value: usize,
}

/// Encodes tuples whose digits each have their own radix, least significant first.
///
/// The radices and place values are stored once; encoded [`Value`]s are just integers.
///
/// ```
/// use solutions::num::mixed_radix::MixedRadix;
///
/// let encoding = MixedRadix::new([3, 4, 2]);
/// let value = encoding.encode([2, 1, 1]);
/// let digits: Vec<_> = encoding.decode(value).collect();
/// ```
pub struct MixedRadix {
    places: Vec<Place>,
    capacity: usize,
}

impl MixedRadix {
    /// Creates an encoding with one radix per digit.
    ///
    /// An empty sequence has one representable value: the empty tuple.
    ///
    /// # Panics
    ///
    /// Panics if a radix is zero or their product overflows [`usize`].
    pub fn new(radices: impl IntoIterator<Item = usize>) -> Self {
        let mut capacity = 1usize;
        let places = radices
            .into_iter()
            .map(|radix| {
                assert!(radix > 0, "Mixed-radix bases must be nonzero");
                let value = capacity;
                capacity = capacity
                    .checked_mul(radix)
                    .expect("Mixed-radix capacity overflow");
                Place { radix, value }
            })
            .collect();
        Self { places, capacity }
    }

    /// Encodes exactly one digit per radix without allocating.
    ///
    /// # Panics
    ///
    /// Panics if the digit count is wrong or a digit is not smaller than its radix.
    pub fn encode(&self, digits: impl IntoIterator<Item = usize>) -> Value {
        self.encode_many(digits.into_iter().map(|digit| [digit]))[0]
    }

    /// Encodes `N` tuples together in one pass, without allocating.
    ///
    /// Each input array supplies one place's digits for all `N` output values,
    /// in radix order. This lets several outputs share a lazily computed input.
    /// For example, `[[2, 1], [1, 3], [1, 0]]` encodes tuples `(2, 1, 1)` and
    /// `(1, 3, 0)` together.
    ///
    /// # Panics
    ///
    /// Panics if the digit count is wrong or any digit is not smaller than its radix.
    pub fn encode_many<const N: usize>(
        &self,
        digits: impl IntoIterator<Item = [usize; N]>,
    ) -> [Value; N] {
        let mut digits = digits.into_iter();
        let mut values = [0; N];
        for place in &self.places {
            let digits = digits
                .next()
                .expect("Mixed-radix encoding has too few digits");
            for (value, digit) in values.iter_mut().zip(digits) {
                assert!(digit < place.radix, "Mixed-radix digit out of range");
                *value += digit * place.value;
            }
        }
        assert!(
            digits.next().is_none(),
            "Mixed-radix encoding has too many digits"
        );
        values.map(Value)
    }

    /// Decodes digits in the same order as the radices, without allocating.
    ///
    /// # Panics
    ///
    /// Panics if the value is outside this encoding's capacity.
    pub fn decode(&self, value: Value) -> impl Iterator<Item = usize> + '_ {
        assert!(value.0 < self.capacity, "Mixed-radix value out of range");
        let mut remaining = value.0;
        self.places.iter().map(move |place| {
            let digit = remaining % place.radix;
            remaining /= place.radix;
            digit
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_every_configuration() {
        let encoding = MixedRadix::new([3, 4, 2]);

        for a in 0..3 {
            for b in 0..4 {
                for c in 0..2 {
                    let value = encoding.encode([a, b, c]);
                    assert_eq!(usize::from(value), a + 3 * b + 12 * c);
                    assert_eq!(encoding.decode(value).collect::<Vec<_>>(), [a, b, c]);
                }
            }
        }
    }

    #[test]
    fn encodes_many_from_a_single_pass_over_places() {
        let encoding = MixedRadix::new([3, 4, 2]);
        let mut places = 0;
        let values = encoding.encode_many(
            [[2, 1, 0, 2], [1, 3, 2, 0], [1, 0, 1, 0]]
                .into_iter()
                .inspect(|_| places += 1),
        );

        assert_eq!(places, 3);
        assert_eq!(
            values,
            [[2, 1, 1], [1, 3, 0], [0, 2, 1], [2, 0, 0]].map(|digits| encoding.encode(digits)),
        );
        assert_eq!(
            MixedRadix::new([]).encode_many::<4>([]).map(usize::from),
            [0; 4],
        );
    }

    #[test]
    #[should_panic(expected = "Mixed-radix digit out of range")]
    fn encode_many_checks_every_output_digit() {
        MixedRadix::new([3, 4]).encode_many([[1, 2], [0, 4]]);
    }

    #[test]
    fn handles_empty_and_unit_radices() {
        let empty = MixedRadix::new([]);
        let value = empty.encode([]);
        assert_eq!(usize::from(value), 0);
        assert_eq!(empty.decode(value).count(), 0);

        let encoding = MixedRadix::new([1, 3, 1]);
        let value = encoding.encode([0, 2, 0]);
        assert_eq!(usize::from(value), 2);
        assert_eq!(encoding.decode(value).collect::<Vec<_>>(), [0, 2, 0]);
    }

    #[test]
    #[should_panic(expected = "Mixed-radix bases must be nonzero")]
    fn rejects_zero_radix() {
        MixedRadix::new([3, 0, 2]);
    }

    #[test]
    #[should_panic(expected = "Mixed-radix capacity overflow")]
    fn rejects_capacity_overflow() {
        MixedRadix::new([usize::MAX, 2]);
    }

    #[test]
    #[should_panic(expected = "Mixed-radix digit out of range")]
    fn rejects_out_of_range_digit() {
        MixedRadix::new([3, 4]).encode([3, 0]);
    }

    #[test]
    #[should_panic(expected = "Mixed-radix encoding has too few digits")]
    fn rejects_missing_digit() {
        MixedRadix::new([3, 4]).encode([1]);
    }

    #[test]
    #[should_panic(expected = "Mixed-radix encoding has too many digits")]
    fn rejects_extra_digit() {
        MixedRadix::new([3, 4]).encode([1, 2, 0]);
    }

    #[test]
    #[should_panic(expected = "Mixed-radix value out of range")]
    fn rejects_value_outside_capacity() {
        let value = MixedRadix::new([25]).encode([24]);
        MixedRadix::new([24]).decode(value).count();
    }
}
