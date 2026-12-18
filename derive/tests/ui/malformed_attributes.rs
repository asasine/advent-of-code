use derive::ParseChar;

#[derive(ParseChar)]
enum Bare {
    #[pattern]
    Path,
}

#[derive(ParseChar)]
enum NameValue {
    #[pattern = '.']
    Path,
}

#[derive(ParseChar)]
enum Empty {
    #[pattern()]
    Path,
}

#[derive(ParseChar)]
enum StringLiteral {
    #[pattern(".")]
    Path,
}

#[derive(ParseChar)]
enum MultipleCharacters {
    #[pattern('.', '#')]
    Path,
}

fn main() {}
