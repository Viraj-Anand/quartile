use super::{Aggregate, Aggregator, kind};

pub const AGGREGATES: &[Aggregate] = &[Aggregate {
    name: "sum",
    about: "Adds the values up.",
    example: &[1.0, 2.0, 6.0],
    gives: "9.0",
    kinds: &[kind::<Ints>(), kind::<Floats>()],
}];

#[derive(Default, Clone)]
struct Ints(i128);

impl Aggregator for Ints {
    type In = i64;
    type Out = i64;
    fn add(&mut self, v: i64) {
        self.0 += v as i128;
    }
    fn merge(&mut self, later: Self) {
        self.0 += later.0;
    }
    fn finish(self) -> i64 {
        i64::try_from(self.0).unwrap_or_else(|_| {
            crate::host::stop("a `sum` does not fit in a 64-bit int; sum floats instead")
        })
    }
}

#[derive(Default, Clone)]
struct Floats(f64);

impl Aggregator for Floats {
    type In = f64;
    type Out = f64;
    fn add(&mut self, v: f64) {
        self.0 += v;
    }
    fn merge(&mut self, later: Self) {
        self.0 += later.0;
    }
    fn finish(self) -> f64 {
        self.0
    }
}
