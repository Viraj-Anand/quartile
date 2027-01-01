use super::{Code, Function};

pub const FUNCTIONS: &[Function] = &[
    Function {
        name: "to_float",
        about: "Reads a number, or gives missing.",
        example: "to_float(\"oops\") ?? -1.0",
        gives: "-1.0",
        code: Code::StrToMaybeFloat(|s| s.trim().parse().ok()),
    },
];
