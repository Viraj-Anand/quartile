use super::{Code, Function};

pub const FUNCTIONS: &[Function] = &[
    Function {
        name: "upper",
        about: "Capital letters.",
        example: "upper(\"abc\")",
        gives: "ABC",
        code: Code::StrToStr(str::to_uppercase),
    },
];
