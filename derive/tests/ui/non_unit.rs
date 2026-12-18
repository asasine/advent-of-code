use derive::ParseChar;

#[derive(ParseChar)]
enum MultipleTuple {
    Pair(u8, u8),
}

#[derive(ParseChar)]
enum MultipleNamed {
    Pair { first: u8, second: u8 },
}

#[derive(ParseChar)]
enum EmptyTuple {
    Empty(),
}

#[derive(ParseChar)]
enum EmptyNamed {
    Empty {},
}

#[derive(ParseChar)]
enum FieldAttribute {
    Inner(#[pattern('.')] u8),
}

fn main() {}
