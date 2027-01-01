use super::{Code, Function};

pub const FUNCTIONS: &[Function] = &[
    Function {
        name: "slice",
        about: "Part of a text: a start position, counted from 0, and a length.",
        example: "slice(\"2026-12-31\", 0, 4)",
        gives: "2026",
        code: Code::StrInt2ToStr(|s, start, len| {
        s.chars().skip(start.max(0) as usize).take(len.max(0) as usize).collect()
    }),
    },
];
