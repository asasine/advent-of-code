use derive::ParseChar;

#[derive(ParseChar)]
enum Cell {
    #[char('.')]
    Path,
    #[char('\u{2e}')]
    Wall,
}

fn main() {}
