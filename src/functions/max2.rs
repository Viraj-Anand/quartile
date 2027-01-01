use super::{Code, Function};

pub const FUNCTIONS: &[Function] = &[
    Function {
        name: "max2",
        about: "The larger of two numbers.",
        example: "max2(4, 7)",
        gives: "7",
        code: Code::Int2ToInt(std::cmp::max),
    },
    Function {
        name: "max2",
        about: "The larger of two numbers.",
        example: "max2(4.5, 7)",
        gives: "7.0",
        code: Code::Float2ToFloat(f64::max),
    },
];
