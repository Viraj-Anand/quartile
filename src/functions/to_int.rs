use super::{Code, Function};

pub const FUNCTIONS: &[Function] = &[
    Function {
        name: "to_int",
        about: "Reads a whole number, or gives missing.",
        example: "to_int(\"42\") ?? 0",
        gives: "42",
        code: Code::StrToMaybeInt(|s| s.trim().parse().ok().filter(|v| *v != i64::MIN)),
    },
];
