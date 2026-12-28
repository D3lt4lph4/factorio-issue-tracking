//! Builder of the domain lines the validations are tested on.

use factory_domain::aggregates::floor_configuration::shipping::Shipping;
use factory_domain::computed::floor_plan::exit_plan::Exit;
use factory_domain::computed::floor_plan::line_destination::LineDestination;
use factory_domain::computed::floor_plan::line_plan::Line;
use factory_domain::computed::floor_plan::step_plan::Step;
use factory_domain::computed::floor_plan::storage_plan::Storage;
use factory_domain::label::Label;

/// A line of the factory `Main` that ends, with no step and nothing optional. Its main label is `cat::` and its key.
pub fn line(key: &str) -> Line {
    Line {
        key: key.to_string(),
        name: key.to_string(),
        factory_name: "Main".to_string(),
        steps: vec![],
        exits: vec![],
        storage: None,
        main_label: Label::from(format!("cat::{key}")),
        only: None,
        group: None,
        parked_tanks: vec![],
        ships_by: Shipping::Rocket,
        destination: LineDestination::EndsAt {
            final_state: "done".to_string(),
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
    fn of_main_label(self, main_label: &str) -> Line;
    fn feeding(self, target_line_key: &str) -> Line;
    fn in_factory(self, factory_name: &str) -> Line;
    fn shipping_by_train(self) -> Line;
    fn in_group(self, group: &str) -> Line;
}

impl LineBuilder for Line {
    fn with_step_label(mut self, label: &str) -> Line {
        self.steps.push(Step {
            name: "Step".to_string(),
            label: Label::from(label),
            place_count: 1,
            expected_days: 1.0,
            requires: vec![],
        });
        self
    }

    fn with_exit_label(mut self, label: &str) -> Line {
        self.exits.push(Exit {
            name: "Exit".to_string(),
            label: Label::from(label),
        });
        self
    }

    fn with_storage_label(mut self, label: &str) -> Line {
        self.storage = Some(Storage {
            name: "Backlog".to_string(),
            label: Label::from(label),
            capacity: None,
            priority_prefix: "priority::".to_string(),
        });
        self
    }

    fn of_main_label(mut self, main_label: &str) -> Line {
        self.main_label = Label::from(main_label);
        self
    }

    fn feeding(mut self, target_line_key: &str) -> Line {
        self.destination = LineDestination::Feeds {
            line_key: target_line_key.to_string(),
        };
        self
    }

    fn in_factory(mut self, factory_name: &str) -> Line {
        self.factory_name = factory_name.to_string();
        self
    }

    fn shipping_by_train(mut self) -> Line {
        self.ships_by = Shipping::Train;
        self
    }

    fn in_group(mut self, group: &str) -> Line {
        self.group = Some(group.to_string());
        self
    }
}
