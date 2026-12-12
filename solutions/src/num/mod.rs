//! Utilities for working with numbers.

pub mod mixed_radix;

pub mod u64 {
    /// Returns the number of digits in a number.
    pub fn digits(n: u64) -> u32 {
        n.checked_ilog10().map(|d| d + 1).unwrap_or(1)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_digits() {
            assert_eq!(digits(0), 1);
            assert_eq!(digits(1), 1);
            assert_eq!(digits(9), 1);
            assert_eq!(digits(10), 2);
            assert_eq!(digits(99), 2);
            assert_eq!(digits(100), 3);
            assert_eq!(digits(999), 3);
            assert_eq!(digits(1000), 4);
            assert_eq!(digits(18446744073709551615), 20); // u64::MAX
        }
    }
}

pub mod usize {
    /// Returns the number of digits in a number.
    pub fn digits(n: usize) -> u32 {
        n.checked_ilog10().map(|d| d + 1).unwrap_or(1)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_digits() {
            assert_eq!(digits(0), 1);
            assert_eq!(digits(1), 1);
            assert_eq!(digits(9), 1);
            assert_eq!(digits(10), 2);
            assert_eq!(digits(99), 2);
            assert_eq!(digits(100), 3);
            assert_eq!(digits(999), 3);
            assert_eq!(digits(1000), 4);
        }
    }
}
