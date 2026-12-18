use derive::ParseChar;

#[derive(ParseChar)]
#[pattern('.')]
enum Cell {
    #[pattern('.')]
    Path,
}

fn main() {}
