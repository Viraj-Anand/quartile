use super::{Code, Function};

pub const FUNCTIONS: &[Function] = &[
    Function {
        name: "floor",
        about: "Rounds down to a whole number.",
        example: "floor(2.7)",
        gives: "2",
        code: Code::FloatToInt(|a| a.floor() as i64),
    },
];
