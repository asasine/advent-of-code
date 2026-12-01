use nom::{Parser, character::complete::line_ending, error::ParseError, multi::separated_list0};

/// A combinator that parses newline-delimited `inner`.
///
/// Succeeds even if `inner` does not produce any elements.
///
/// Matches both newline `\n` and carriage return + newline `\r\n`.
pub fn nd0<'a, O, E: ParseError<&'a str>, F>(
    inner: F,
) -> impl Parser<&'a str, Output = Vec<O>, Error = E>
where
    F: Parser<&'a str, Output = O, Error = E>,
{
    separated_list0(line_ending, inner)
}

#[cfg(test)]
mod tests {
    use super::*;
    use nom::{IResult, bytes::complete::tag};

    fn abc(s: &str) -> IResult<&str, Vec<&str>> {
        nd0(tag("abc")).parse(s)
    }

    #[test]
    fn empty_input() {
        assert_eq!(abc(""), Ok(("", vec![])));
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
        assert_eq!(abc("abd"), Ok(("abd", vec![])));
    }
}
