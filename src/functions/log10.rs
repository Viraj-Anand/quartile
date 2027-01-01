use super::{Code, Function};

pub const FUNCTIONS: &[Function] = &[
    Function {
        name: "log10",
        about: "Base 10 logarithm.",
        example: "log10(1000.0)",
        gives: "3.0",
        code: Code::FloatToFloat(f64::log10),
    },
];
