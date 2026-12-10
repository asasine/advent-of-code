use derive::ParseChar;

#[derive(ParseChar)]
enum Cell {
    #[char('.')]
    Path,
    Wall,
}

fn main() {}
