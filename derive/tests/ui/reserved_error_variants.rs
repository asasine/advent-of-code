use derive::ParseChar;

#[derive(ParseChar)]
enum First {
    Unrecognized(char),
}

#[derive(ParseChar)]
enum Second {
    AllFailed(char),
}

fn main() {}
