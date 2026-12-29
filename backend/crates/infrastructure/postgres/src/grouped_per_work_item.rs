use std::collections::HashMap;

/// The things of each work item, by its id, in the order given.
pub(crate) fn grouped_per_work_item<T>(things: Vec<(i64, T)>) -> HashMap<i64, Vec<T>> {
    let mut things_per_work_item: HashMap<i64, Vec<T>> = HashMap::new();
    for (work_item_id, thing) in things {
        things_per_work_item
            .entry(work_item_id)
            .or_default()
            .push(thing);
    }
    things_per_work_item
}
