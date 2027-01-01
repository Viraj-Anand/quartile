use super::{Code, Function};

pub const FUNCTIONS: &[Function] = &[
    Function {
        name: "abs",
        about: "Distance from zero.",
        example: "abs(-3)",
        gives: "3",
        code: Code::IntToInt(|a| a.saturating_abs()),
    },
    Function {
        name: "abs",
        about: "Distance from zero.",
        example: "abs(-2.5)",
        gives: "2.5",
        code: Code::FloatToFloat(f64::abs),
    },
];
