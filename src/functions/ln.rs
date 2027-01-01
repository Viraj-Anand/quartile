use super::{Code, Function};

pub const FUNCTIONS: &[Function] = &[
    Function {
        name: "ln",
        about: "Natural logarithm.",
        example: "ln(1.0)",
        gives: "0.0",
        code: Code::FloatToFloat(f64::ln),
    },
];
