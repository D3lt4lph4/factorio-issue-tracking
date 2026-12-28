use crate::aggregates::synced_work_item::iteration::Iteration;
use chrono::NaiveDate;

/// An iteration without title nor dates.
pub fn iteration() -> Iteration {
    Iteration {
        title: String::new(),
        start_date: None,
        due_date: None,
    }
}

pub trait IterationBuilder {
    fn starting_on(self, start_date: NaiveDate) -> Self;
    fn ending_on(self, due_date: NaiveDate) -> Self;
}

impl IterationBuilder for Iteration {
    fn starting_on(mut self, start_date: NaiveDate) -> Self {
        self.start_date = Some(start_date);
        self
    }

    fn ending_on(mut self, due_date: NaiveDate) -> Self {
        self.due_date = Some(due_date);
        self
    }
}
