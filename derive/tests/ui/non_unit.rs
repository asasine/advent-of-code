use derive::ParseChar;

#[derive(ParseChar)]
enum Tuple {
    #[char('.')]
    Path(u8),
}

#[derive(ParseChar)]
enum Named {
    #[char('.')]
    Path { value: u8 },
}

fn main() {}
