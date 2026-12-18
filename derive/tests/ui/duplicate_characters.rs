use derive::ParseChar;

#[derive(ParseChar)]
enum Cell {
    #[pattern('.')]
    Path,
    #[pattern('\u{2e}')]
    Wall,
}

fn main() {}
