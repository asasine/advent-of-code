use nom::{Parser, character::complete::line_ending, error::ParseError, multi::separated_list1};

/// A combinator that parses newline-delimited `inner`.
///
/// Fails if `inner` does not produce at least one element.
pub fn nd1<'a, O, E: ParseError<&'a str>, F>(
    inner: F,
) -> impl Parser<&'a str, Output = Vec<O>, Error = E>
where
    F: Parser<&'a str, Output = O, Error = E>,
{
    separated_list1(line_ending, inner)
}

#[cfg(test)]
mod tests {
    use super::*;
    use nom::{IResult, bytes::complete::tag};

    fn abc(s: &str) -> IResult<&str, Vec<&str>> {
        nd1(tag("abc")).parse(s)
    }

    #[test]
    fn empty_input() {
        assert!(abc("").is_err());
    }

    #[test]
    fn single_element() {
        assert_eq!(abc("abc"), Ok(("", vec!["abc"])));
    }

    #[test]
    fn multiple_elements() {
        assert_eq!(abc("abc\nabc\nabc"), Ok(("", vec!["abc", "abc", "abc"])));
        assert_eq!(
            abc("abc\r\nabc\r\nabc"),
            Ok(("", vec!["abc", "abc", "abc"]))
        );
        assert_eq!(abc("abc\r\nabc\nabc"), Ok(("", vec!["abc", "abc", "abc"])));
    }

    #[test]
    fn nonmatching() {
        assert!(abc("abd").is_err());
    }
}
