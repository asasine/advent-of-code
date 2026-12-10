use derive::ParseChar;

#[derive(ParseChar)]
struct Struct;

#[derive(ParseChar)]
union Union {
    value: char,
}

fn main() {}
