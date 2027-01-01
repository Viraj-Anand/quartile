use super::{Code, Function};

pub const FUNCTIONS: &[Function] = &[
    Function {
        name: "trim",
        about: "Removes spaces from both ends.",
        example: "trim(\"  hi \")",
        gives: "hi",
        code: Code::StrToStr(|s| s.trim().to_string()),
    },
];
