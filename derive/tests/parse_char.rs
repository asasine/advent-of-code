use derive::ParseChar;

#[derive(Debug, PartialEq, ParseChar)]
enum Cell {
    #[pattern('.')]
    Path = 1,
    #[pattern('#')]
    Wall = 4,
    #[pattern('\u{1f980}')]
    Crab,
    #[pattern('\n')]
    Newline,
    #[pattern('\'')]
    Quote,
}

#[test]
fn roundtrips_characters() {
    for (character, expected) in [
        ('.', Cell::Path),
        ('#', Cell::Wall),
        ('\u{1f980}', Cell::Crab),
        ('\n', Cell::Newline),
        ('\'', Cell::Quote),
    ] {
        let cell = Cell::try_from(character).unwrap();
        assert_eq!(cell, expected);
        assert_eq!(cell.to_string(), character.to_string());
    }
    assert_eq!(Cell::try_from('?'), Err(ParseCellError::Unrecognized('?')));
    assert_eq!(format!("{:>3}", Cell::Wall), "  #");
}

#[derive(Debug, PartialEq, ParseChar)]
enum Generic<const N: usize = 1>
where
    [(); N]: Sized,
{
    #[pattern('x')]
    Value,
}

#[test]
fn preserves_generics_and_where_clause() {
    assert_eq!(Generic::<2>::try_from('x'), Ok(Generic::<2>::Value));
    assert_eq!(Generic::<2>::Value.to_string(), "x");
}

#[derive(Debug, PartialEq, ParseChar)]
enum Nested<T, U, const N: usize = 1>
where
    [(); N]: Sized,
{
    First(T),
    #[pattern('#')]
    Wall,
    Second {
        value: U,
    },
}

struct ParseOnly;

impl TryFrom<char> for ParseOnly {
    type Error = &'static str;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'p' => Ok(Self),
            _ => Err("not p"),
        }
    }
}

struct DisplayOnly;

impl std::fmt::Display for DisplayOnly {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(&'d', f)
    }
}

#[test]
fn nested_variants_delegate_with_literal_priority() {
    assert_eq!(Nested::<Cell, Cell, 2>::try_from('#'), Ok(Nested::Wall));
    assert_eq!(
        Nested::<Cell, Cell>::try_from('.'),
        Ok(Nested::First(Cell::Path))
    );
    assert_eq!(
        Nested::<Cell, Cell>::try_from('?'),
        Err(ParseNestedError::AllFailed {
            character: '?',
            inner_error_0: Some(ParseCellError::Unrecognized('?')),
            inner_error_1: Some(ParseCellError::Unrecognized('?')),
        })
    );
    assert_eq!(
        format!("{:>3}", Nested::<Cell, Cell>::First(Cell::Crab)),
        "  \u{1f980}"
    );
    assert_eq!(
        Nested::<Cell, Cell>::Second { value: Cell::Path }.to_string(),
        "."
    );
}

#[test]
fn parsing_and_display_have_independent_bounds() {
    assert!(matches!(
        Nested::<ParseOnly, Cell>::try_from('p'),
        Ok(Nested::First(ParseOnly))
    ));
    assert!(matches!(
        Nested::<ParseOnly, Cell>::try_from('.'),
        Ok(Nested::Second { value: Cell::Path })
    ));
    let error = Nested::<ParseOnly, Cell>::try_from('?').err().unwrap();
    assert_eq!(
        error,
        ParseNestedError::AllFailed {
            character: '?',
            inner_error_0: Some("not p"),
            inner_error_1: Some(ParseCellError::Unrecognized('?')),
        }
    );
    assert_eq!(
        Nested::<DisplayOnly, Cell>::First(DisplayOnly).to_string(),
        "d"
    );
    assert_eq!(
        Nested::<Cell, DisplayOnly>::Second { value: DisplayOnly }.to_string(),
        "d"
    );
}

#[test]
fn generated_errors_describe_failures_and_expose_inner_sources() {
    let error = Nested::<Cell, Cell>::try_from('?').unwrap_err();
    assert_eq!(
        error.to_string(),
        "failed to parse character '?'; First: unrecognized character '?'; Second: unrecognized character '?'"
    );
    let ParseNestedError::AllFailed { inner_error_0, .. } = error else {
        panic!("expected all nested errors");
    };
    let inner: ParseNestedError<ParseCellError, ParseCellError> =
        ParseNestedError::First(inner_error_0.unwrap());
    assert_eq!(
        std::error::Error::source(&inner).unwrap().to_string(),
        "unrecognized character '?'"
    );
    assert!(std::error::Error::source(&ParseCellError::Unrecognized('?')).is_none());
}

mod public {
    use derive::ParseChar;

    #[derive(ParseChar)]
    pub enum Single<T, const N: usize> {
        Inner(T),
    }

    #[derive(ParseChar)]
    pub enum UnitOnly<const N: usize> {
        #[pattern('x')]
        Value,
    }
}

#[test]
fn generated_errors_preserve_visibility_without_unused_value_generics() {
    let error: public::ParseSingleError<&'static str> =
        public::Single::<ParseOnly, 2>::try_from('?').err().unwrap();
    assert_eq!(
        error,
        public::ParseSingleError::AllFailed {
            character: '?',
            inner_error_0: Some("not p"),
        }
    );
    assert_eq!(
        public::UnitOnly::<2>::try_from('?').err(),
        Some(public::ParseUnitOnlyError::Unrecognized('?'))
    );
}

#[test]
fn inner_error_traits_do_not_restrict_parsing() {
    struct Rejects;
    struct OpaqueError(char);

    impl TryFrom<char> for Rejects {
        type Error = OpaqueError;

        fn try_from(value: char) -> Result<Self, Self::Error> {
            Err(OpaqueError(value))
        }
    }

    let error = public::Single::<Rejects, 1>::try_from('?').err().unwrap();
    let public::ParseSingleError::AllFailed {
        character,
        inner_error_0,
    } = error
    else {
        panic!("expected all nested errors");
    };
    assert_eq!(character, '?');
    assert!(matches!(inner_error_0, Some(OpaqueError('?'))));
}

#[test]
fn patterns_match_ranges_alternatives_and_parentheses() {
    #[derive(Debug, PartialEq, ParseChar)]
    enum Patterned {
        #[pattern(('.'))]
        Empty,
        #[pattern('0'..='9' | 'A'..='Z' | 'a'..='z')]
        Alphanumeric { value: char },
        #[pattern(| '\u{1f980}' | '\u{3bb}')]
        Unicode(char),
    }

    assert_eq!(Patterned::try_from('.'), Ok(Patterned::Empty));
    for character in ['0', '9', 'A', 'Z', 'a', 'z'] {
        let parsed = Patterned::try_from(character).unwrap();
        assert_eq!(parsed, Patterned::Alphanumeric { value: character });
        assert_eq!(parsed.to_string(), character.to_string());
    }
    for character in ['\u{1f980}', '\u{3bb}'] {
        let parsed = Patterned::try_from(character).unwrap();
        assert_eq!(parsed, Patterned::Unicode(character));
        assert_eq!(parsed.to_string(), character.to_string());
    }
    for character in ['/', ':', '@', '[', '`', '{', '?'] {
        assert_eq!(
            Patterned::try_from(character),
            Err(ParsePatternedError::Unrecognized(character))
        );
    }
}

#[test]
fn explicit_patterns_take_priority_over_unannotated_fallbacks() {
    #[derive(Debug, PartialEq, ParseChar)]
    enum Routed<T> {
        Fallback(T),
        #[pattern('a'..='z')]
        Letter(char),
        #[pattern('_')]
        Underscore {
            value: char,
        },
        #[pattern('#')]
        Literal,
    }

    assert_eq!(Routed::<char>::try_from('#'), Ok(Routed::Literal));
    assert_eq!(Routed::<char>::try_from('a'), Ok(Routed::Letter('a')));
    assert_eq!(
        Routed::<char>::try_from('_'),
        Ok(Routed::Underscore { value: '_' })
    );
    assert_eq!(Routed::<char>::try_from('?'), Ok(Routed::Fallback('?')));

    #[derive(Debug, PartialEq, ParseChar)]
    enum Wildcard {
        #[pattern(_)]
        Any(char),
    }

    assert_eq!(Wildcard::try_from('?'), Ok(Wildcard::Any('?')));
    assert_eq!(Wildcard::Any('?').to_string(), "?");
}

#[test]
fn only_matching_nested_parsers_are_attempted_and_reported() {
    #[derive(Debug, PartialEq)]
    struct Reject<const ID: u8>;

    impl<const ID: u8> std::fmt::Display for Reject<ID> {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            std::fmt::Display::fmt(&ID, f)
        }
    }

    impl<const ID: u8> TryFrom<char> for Reject<ID> {
        type Error = u8;

        fn try_from(value: char) -> Result<Self, Self::Error> {
            match ID {
                1 => assert!(value.is_ascii_lowercase()),
                2 => assert!(value.is_ascii_digit()),
                _ => {}
            }
            Err(ID)
        }
    }

    #[derive(Debug, PartialEq, ParseChar)]
    enum Routed {
        Fallback(Reject<3>),
        #[pattern('a'..='z')]
        Letter(Reject<1>),
        #[pattern('0'..='9')]
        Digit(Reject<2>),
    }

    for (character, letter_error, digit_error) in [
        ('a', Some(1), None),
        ('0', None, Some(2)),
        ('?', None, None),
    ] {
        assert_eq!(
            Routed::try_from(character),
            Err(ParseRoutedError::AllFailed {
                character,
                inner_error_0: Some(3),
                inner_error_1: letter_error,
                inner_error_2: digit_error,
            })
        );
    }
}
