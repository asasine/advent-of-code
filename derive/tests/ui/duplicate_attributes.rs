use derive::ParseChar;

#[derive(ParseChar)]
enum Cell {
    #[pattern('.')]
    #[pattern('#')]
    Path,
}

#[derive(ParseChar)]
enum Nested {
    #[pattern('a'..='z')]
    #[pattern('0'..='9')]
    Value(char),
}

fn main() {}
