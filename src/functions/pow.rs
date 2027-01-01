use super::{Code, Function};

pub const FUNCTIONS: &[Function] = &[
    Function {
        name: "pow",
        about: "Raises a number to a power.",
        example: "pow(2.0, 10.0)",
        gives: "1024.0",
        code: Code::Float2ToFloat(f64::powf),
    },
];
