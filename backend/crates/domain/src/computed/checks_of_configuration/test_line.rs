//! Builder of the domain lines the validations are tested on.

use crate::aggregates::floor_configuration::shipping::Shipping;
use crate::computed::floor_plan::exit_plan::ExitPlan;
use crate::computed::floor_plan::line_destination::LineDestination;
use crate::computed::floor_plan::line_plan::LinePlan;
use crate::computed::floor_plan::step_plan::StepPlan;
use crate::computed::floor_plan::storage_plan::StoragePlan;
use crate::label::Label;

/// A line of the factory `Main` that ends, with no step and nothing optional. Its main label is `cat::` and its key.
pub fn line(key: &str) -> LinePlan {
    LinePlan {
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
    fn with_step_label(self, label: &str) -> LinePlan;
    /// Adds the exit `Exit` of that label.
    fn with_exit_label(self, label: &str) -> LinePlan;
    /// Gives the line the storage `Backlog` of that label.
    fn with_storage_label(self, label: &str) -> LinePlan;
    fn of_main_label(self, main_label: &str) -> LinePlan;
    fn feeding(self, target_line_key: &str) -> LinePlan;
    fn in_factory(self, factory_name: &str) -> LinePlan;
    fn shipping_by_train(self) -> LinePlan;
    fn in_group(self, group: &str) -> LinePlan;
}

impl LineBuilder for LinePlan {
    fn with_step_label(mut self, label: &str) -> LinePlan {
        self.steps.push(StepPlan {
            name: "Step".to_string(),
            label: Label::from(label),
            place_count: 1,
            expected_days: 1.0,
            requires: vec![],
        });
        self
    }

    fn with_exit_label(mut self, label: &str) -> LinePlan {
        self.exits.push(ExitPlan {
            name: "Exit".to_string(),
            label: Label::from(label),
        });
        self
    }

    fn with_storage_label(mut self, label: &str) -> LinePlan {
        self.storage = Some(StoragePlan {
            name: "Backlog".to_string(),
            label: Label::from(label),
            capacity: None,
            priority_prefix: "priority::".to_string(),
        });
        self
    }

    fn of_main_label(mut self, main_label: &str) -> LinePlan {
        self.main_label = Label::from(main_label);
        self
    }

    fn feeding(mut self, target_line_key: &str) -> LinePlan {
        self.destination = LineDestination::Feeds {
            line_key: target_line_key.to_string(),
        };
        self
    }

    fn in_factory(mut self, factory_name: &str) -> LinePlan {
        self.factory_name = factory_name.to_string();
        self
    }

    fn shipping_by_train(mut self) -> LinePlan {
        self.ships_by = Shipping::Train;
        self
    }

    fn in_group(mut self, group: &str) -> LinePlan {
        self.group = Some(group.to_string());
        self
    }
}
