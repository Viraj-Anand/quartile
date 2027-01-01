use super::{Code, Function};

pub const FUNCTIONS: &[Function] = &[
    Function {
        name: "starts_with",
        about: "Whether a text starts with another.",
        example: "starts_with(\"data\", \"da\")",
        gives: "true",
        code: Code::Str2ToBool(|s, start| s.starts_with(start)),
    },
];
