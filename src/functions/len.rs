use super::{Code, Function};

pub const FUNCTIONS: &[Function] = &[
    Function {
        name: "len",
        about: "Number of characters.",
        example: "len(\"café\")",
        gives: "4",
        code: Code::StrToInt(|s| s.chars().count() as i64),
    },
];
