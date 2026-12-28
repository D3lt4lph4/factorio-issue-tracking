use chrono::{DateTime, Utc};
use factory_domain::computed::floor_plan::storage_plan::StoragePlan;
use factory_domain::label::Label;

use crate::rules::storage_priority::random_priority_number;
use crate::world::World;

impl World {
    /// Gives the issue the label of the storage, usually with a priority.
    pub fn put_in_storage(
        &mut self,
        storage: &StoragePlan,
        issue_id: i64,
        stored_at: DateTime<Utc>,
    ) {
        self.add_label(issue_id, &storage.label, stored_at);
        if let Some(priority_number) = random_priority_number(&mut self.random) {
            let priority_label: Label =
                Label::from(format!("{}{priority_number}", storage.priority_prefix));
            self.add_label(issue_id, &priority_label, stored_at);
        }
    }
}
