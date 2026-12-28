use factory_domain::aggregates::floor_configuration::line_only::LineOnly;
use factory_domain::aggregates::floor_configuration::shipping::Shipping;
use factory_domain::computed::floor_plan::exit_plan::Exit;
use factory_domain::computed::floor_plan::line_destination::LineDestination;
use factory_domain::computed::floor_plan::line_plan::Line;
use factory_domain::computed::floor_plan::parked_tank_plan::ParkedTank;
use factory_domain::computed::floor_plan::step_plan::Step;
use factory_domain::computed::floor_plan::storage_plan::Storage;
use factory_domain::label::Label;

/// A line of the factory `Main`, named after its key, that ends, without any step yet. Its main label is `cat::` and its
/// key: `cat::dev` for the line `dev`.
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
            final_state: "released".to_string(),
        },
    }
}

/// Exits, storages and parked tanks are named after their label.
pub trait LineBuilder {
    /// One more step, after those the line has.
    fn with_step(self, step: Step) -> Self;
    fn with_exit(self, label: &str) -> Self;
    /// A storage without a capacity, with the priority prefix `priority::`.
    fn with_storage(self, label: &str) -> Self;
    fn with_storage_of_capacity(self, label: &str, capacity: u32) -> Self;
    /// One more parked tank, after those the line has.
    fn with_parked_tank(self, label: &str) -> Self;
    fn of_main_label(self, main_label: &str) -> Self;
    fn feeding(self, fed_line_key: &str) -> Self;
    fn shipping_by_train(self) -> Self;
    /// Restricts the line to the work items of a client, by its key.
    fn only_for_client(self, client_key: &str) -> Self;
    /// Restricts the line to the work items created by e-mail.
    fn only_for_emails(self) -> Self;
    /// Restricts the line to the work items not created by e-mail.
    fn only_for_no_email(self) -> Self;
}

impl LineBuilder for Line {
    fn with_step(mut self, step: Step) -> Self {
        self.steps.push(step);
        self
    }

    fn with_exit(mut self, label: &str) -> Self {
        self.exits.push(Exit {
            name: label.to_string(),
            label: Label::from(label),
        });
        self
    }

    fn with_storage(mut self, label: &str) -> Self {
        self.storage = Some(storage(label));
        self
    }

    fn with_storage_of_capacity(mut self, label: &str, capacity: u32) -> Self {
        self.storage = Some(Storage {
            capacity: Some(capacity),
            ..storage(label)
        });
        self
    }

    fn with_parked_tank(mut self, label: &str) -> Self {
        self.parked_tanks.push(ParkedTank {
            name: label.to_string(),
            label: Label::from(label),
        });
        self
    }

    fn of_main_label(mut self, main_label: &str) -> Self {
        self.main_label = Label::from(main_label);
        self
    }

    fn feeding(mut self, fed_line_key: &str) -> Self {
        self.destination = LineDestination::Feeds {
            line_key: fed_line_key.to_string(),
        };
        self
    }

    fn shipping_by_train(mut self) -> Self {
        self.ships_by = Shipping::Train;
        self
    }

    fn only_for_client(mut self, client_key: &str) -> Self {
        let line_only: &mut LineOnly = self.only.get_or_insert(NO_RESTRICTION);
        line_only.client = Some(client_key.to_string());
        self
    }

    fn only_for_emails(mut self) -> Self {
        let line_only: &mut LineOnly = self.only.get_or_insert(NO_RESTRICTION);
        line_only.by_email = Some(true);
        self
    }

    fn only_for_no_email(mut self) -> Self {
        let line_only: &mut LineOnly = self.only.get_or_insert(NO_RESTRICTION);
        line_only.by_email = Some(false);
        self
    }
}

const NO_RESTRICTION: LineOnly = LineOnly {
    client: None,
    by_email: None,
};

fn storage(label: &str) -> Storage {
    Storage {
        name: label.to_string(),
        label: Label::from(label),
        capacity: None,
        priority_prefix: "priority::".to_string(),
    }
}
