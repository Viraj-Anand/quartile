use super::{Code, Date, Function};

pub const FUNCTIONS: &[Function] = &[Function {
    name: "month_start",
    about: "The first day of the month, to group dates by month.",
    example: "month_start(@2026-12-31)",
    gives: "2026-12-01",
    code: Code::DateToDate(|d| Date(d.0 - d.parts().2 + 1)),
}];
