use derive::ParseChar;

#[derive(ParseChar)]
enum Cell {
    #[pattern('.')]
    Path,
    Wall,
}

fn main() {}
