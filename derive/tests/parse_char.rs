use derive::ParseChar;

#[derive(Debug, PartialEq, ParseChar)]
enum Cell {
    #[char('.')]
    Path = 1,
    #[char('#')]
    Wall = 4,
    #[char('\u{1f980}')]
    Crab,
    #[char('\n')]
    Newline,
    #[char('\'')]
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
    assert_eq!(Cell::try_from('?'), Err('?'));
    assert_eq!(format!("{:>3}", Cell::Wall), "  #");
}

#[derive(Debug, PartialEq, ParseChar)]
enum Generic<const N: usize = 1>
where
    [(); N]: Sized,
{
    #[char('x')]
    Value,
}

#[test]
fn preserves_generics_and_where_clause() {
    assert_eq!(Generic::<2>::try_from('x'), Ok(Generic::<2>::Value));
    assert_eq!(Generic::<2>::Value.to_string(), "x");
}
