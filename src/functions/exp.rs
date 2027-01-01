use super::{Code, Function};

pub const FUNCTIONS: &[Function] = &[
    Function {
        name: "exp",
        about: "e raised to a power.",
        example: "exp(0.0)",
        gives: "1.0",
        code: Code::FloatToFloat(f64::exp),
    },
];
