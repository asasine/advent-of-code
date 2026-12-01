use nom::{Parser, character::complete::multispace0, error::ParseError, sequence::delimited};

/// A combinator that takes a parser `inner` and produces a parser that also consumes both leading and
/// trailing whitespace, returning the output of `inner`.
pub fn ws<'a, O, E: ParseError<&'a str>, F>(inner: F) -> impl Parser<&'a str, Output = O, Error = E>
where
    F: Parser<&'a str, Output = O, Error = E>,
{
    delimited(multispace0, inner, multispace0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use nom::{IResult, bytes::tag};

    fn abc(s: &str) -> IResult<&str, &str> {
        ws(tag("abc")).parse(s)
    }

    #[test]
    fn leading_and_trailing() {
        assert_eq!(abc("   \n\tabc  \t\n"), Ok(("", "abc")));
    }

    #[test]
    fn failure_propagates() {
        assert_eq!(
            abc("  abd  "),
            Err(nom::Err::Error(nom::error::Error {
                input: "abd  ",
                code: nom::error::ErrorKind::Tag
            }))
        );
    }
}
