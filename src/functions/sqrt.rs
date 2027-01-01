use super::{Code, Function};

pub const FUNCTIONS: &[Function] = &[
    Function {
        name: "sqrt",
        about: "Square root.",
        example: "sqrt(9.0)",
        gives: "3.0",
        code: Code::FloatToFloat(f64::sqrt),
    },
];
