use super::{Code, Function};

pub const FUNCTIONS: &[Function] = &[
    Function {
        name: "lower",
        about: "Small letters.",
        example: "lower(\"ABC\")",
        gives: "abc",
        code: Code::StrToStr(str::to_lowercase),
    },
];
