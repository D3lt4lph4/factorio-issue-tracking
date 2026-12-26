//! The invariants of the model (`model/model.toml`), one per file, each checked on every case of a small size: every
//! small floor configuration the checks accept, with every small work item.
//! It must not contain hand-picked cases, and an invariant is stated without calling the function it protects.

mod accepted_floor_configurations;
mod at_most_one_line;
mod every_sequence;
mod exactly_one_place;
mod feeds_never_loops;
mod feeds_stays_in_one_factory;
mod held_by_the_line_that_takes_it;
mod lines_taking_work_item;
mod priority_lists_main_labels_once;
mod small_feeding_configurations;
mod small_floor_configurations;
mod small_work_items;
