use derive::ParseChar;

#[derive(ParseChar)]
#[char('.')]
enum Cell {
    #[char('.')]
    Path,
}

fn main() {}
