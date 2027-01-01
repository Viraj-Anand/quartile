use super::{Code, Function};

pub const FUNCTIONS: &[Function] = &[
    Function {
        name: "replace",
        about: "Replaces every occurrence of a text.",
        example: "replace(\"a-b-c\", \"-\", \"+\")",
        gives: "a+b+c",
        code: Code::Str3ToStr(|s, from, to| s.replace(from, to)),
    },
];
