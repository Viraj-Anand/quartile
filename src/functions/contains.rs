use super::{Code, Function};

pub const FUNCTIONS: &[Function] = &[
    Function {
        name: "contains",
        about: "Whether a text contains another.",
        example: "contains(\"data science\", \"sci\")",
        gives: "true",
        code: Code::Str2ToBool(|s, part| s.contains(part)),
    },
];
