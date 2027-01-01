use super::{Aggregate, Aggregator, kind};

/// `count()` takes no column, so the compiler feeds it one value per row.
pub const AGGREGATES: &[Aggregate] = &[Aggregate {
    name: "count",
    about: "How many rows there are. Takes no column.",
    example: &[5.0, 5.0, 5.0],
    gives: "3",
    kinds: &[kind::<Count>()],
}];

#[derive(Default, Clone)]
struct Count(i64);

impl Aggregator for Count {
    type In = i64;
    type Out = i64;
    fn add(&mut self, _: i64) {
        self.0 += 1;
    }
    fn merge(&mut self, later: Self) {
        self.0 += later.0;
    }
    fn finish(self) -> i64 {
        self.0
    }
}
