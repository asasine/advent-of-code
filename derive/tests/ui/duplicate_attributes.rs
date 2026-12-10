use derive::ParseChar;

#[derive(ParseChar)]
enum Cell {
    #[char('.')]
    #[char('#')]
    Path,
}

fn main() {}
