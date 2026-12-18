use derive::ParseChar;

#[derive(ParseChar)]
enum Range {
    #[pattern('a'..='z')]
    Letter,
}

#[derive(ParseChar)]
enum Alternatives {
    #[pattern('a' | 'b')]
    Letter,
}

#[derive(ParseChar)]
enum Wildcard {
    #[pattern(_)]
    Any,
}

fn main() {}
