use derive::ParseChar;

#[derive(ParseChar)]
enum Bare {
    #[char]
    Path,
}

#[derive(ParseChar)]
enum NameValue {
    #[char = '.']
    Path,
}

#[derive(ParseChar)]
enum Empty {
    #[char()]
    Path,
}

#[derive(ParseChar)]
enum StringLiteral {
    #[char(".")]
    Path,
}

#[derive(ParseChar)]
enum MultipleCharacters {
    #[char('.', '#')]
    Path,
}

fn main() {}
