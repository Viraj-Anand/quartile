use super::{Code, Function};

pub const FUNCTIONS: &[Function] = &[
    Function {
        name: "min2",
        about: "The smaller of two numbers.",
        example: "min2(4, 7)",
        gives: "4",
        code: Code::Int2ToInt(std::cmp::min),
    },
    Function {
        name: "min2",
        about: "The smaller of two numbers.",
        example: "min2(4.5, 7)",
        gives: "4.5",
        code: Code::Float2ToFloat(f64::min),
    },
];
