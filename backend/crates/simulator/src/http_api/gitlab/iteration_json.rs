use serde_json::{Value, json};

use crate::http_api::gitlab::made_up_ids::MADE_UP_GROUP_ID;
use crate::http_api::gitlab::web_address::WEB_ADDRESS;
use crate::world::iteration_dates::IterationDates;

/// GitLab's code for an iteration that is running, answered for every iteration, ended or not.
const RUNNING_STATE_NUMBER: i64 = 2;

/// The iteration an issue is in.
pub fn iteration_json(iteration_number: i64) -> Value {
    let iteration_dates: IterationDates = IterationDates::of(iteration_number);
    let iteration_id: i64 = iteration_number + 1;
    json!({
        "id": iteration_id,
        "iid": iteration_id,
        "sequence": iteration_id,
        "group_id": MADE_UP_GROUP_ID,
        "title": format!("Sprint {iteration_number}"),
        "state": RUNNING_STATE_NUMBER,
        "start_date": iteration_dates.first_day,
        "due_date": iteration_dates.last_day,
        "web_url": format!("{WEB_ADDRESS}/groups/iterations/{iteration_id}"),
    })
}
