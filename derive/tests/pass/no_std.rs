#![no_std]

extern crate std as runtime;

use derive::ParseChar;

#[derive(ParseChar)]
enum Inner {
    #[pattern('a')]
    Letter,
}

#[derive(ParseChar)]
enum Outer {
    #[pattern('a'..='z')]
    First(Inner),
    Second(Inner),
}

fn main() {
    let result = <Outer as core::convert::TryFrom<char>>::try_from('?');
    core::assert!(core::matches!(
        result,
        core::result::Result::Err(ParseOuterError::AllFailed {
            character: '?',
            inner_error_0: core::option::Option::None,
            inner_error_1: core::option::Option::Some(ParseInnerError::Unrecognized('?')),
        })
    ));
}
