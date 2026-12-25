//! Builder of the domain lines the validations are tested on.

use factory_domain::line::{ColumnFlow, Exit, Line, LineDestination, Shipping};
use factory_domain::step::Step;
use factory_domain::storage::Storage;

/// A line of the factory `Main` that ends, with no step and nothing optional.
pub fn line(key: &str) -> Line {
    Line {
        key: key.to_string(),
        name: key.to_string(),
        factory_name: "Main".to_string(),
        steps: vec![],
        exits: vec![],
        storage: None,
        category: None,
        only: None,
        group: None,
        flows: ColumnFlow::Down,
        parked: vec![],
        ships_by: Shipping::Rocket,
        destination: LineDestination::EndsAt {
            state: "done".to_string(),
        },
    }
}

pub trait LineBuilder {
    /// Adds the step `Step` of that label.
    fn with_step_label(self, label: &str) -> Line;
    /// Adds the exit `Exit` of that label.
    fn with_exit_label(self, label: &str) -> Line;
    /// Gives the line the storage `Backlog` of that label.
    fn with_storage_label(self, label: &str) -> Line;
    fn in_category(self, category: &str) -> Line;
    fn feeding(self, target_line_key: &str) -> Line;
    fn in_factory(self, factory_name: &str) -> Line;
    /// Makes the line a column that runs this way.
    fn shipping_by_train(self, column_flow: ColumnFlow) -> Line;
}

impl LineBuilder for Line {
    fn with_step_label(mut self, label: &str) -> Line {
        self.steps.push(Step {
            name: "Step".to_string(),
            label: label.to_string(),
            places: 1,
            expected_days: 1.0,
            requires: vec![],
        });
        self
    }

    fn with_exit_label(mut self, label: &str) -> Line {
        self.exits.push(Exit {
            name: "Exit".to_string(),
            label: label.to_string(),
        });
        self
    }

    fn with_storage_label(mut self, label: &str) -> Line {
        self.storage = Some(Storage {
            name: "Backlog".to_string(),
            label: label.to_string(),
            capacity: None,
            priority_prefix: "priority::".to_string(),
        });
        self
    }

    fn in_category(mut self, category: &str) -> Line {
        self.category = Some(category.to_string());
        self
    }

    fn feeding(mut self, target_line_key: &str) -> Line {
        self.destination = LineDestination::Feeds {
            line: target_line_key.to_string(),
        };
        self
    }

    fn in_factory(mut self, factory_name: &str) -> Line {
        self.factory_name = factory_name.to_string();
        self
    }

    fn shipping_by_train(mut self, column_flow: ColumnFlow) -> Line {
        self.ships_by = Shipping::Train;
        self.flows = column_flow;
        self
    }
}
