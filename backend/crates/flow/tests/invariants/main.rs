//! The invariants of the model (`model/model.toml`), one per file, each checked on every case of a small size: every
//! small floor configuration the checks accept, with every small work item.
//! It must not contain hand-picked cases, and an invariant is stated without calling the function it protects.
//! What the invariants of the configuration alone use too is in `config`, which this crate may read and not the reverse.

#[path = "../../../config/tests/invariants/accepted_floor_configurations.rs"]
mod accepted_floor_configurations;
mod at_most_one_line;
#[path = "../../../config/tests/invariants/every_sequence.rs"]
mod every_sequence;
mod exactly_one_place;
mod feeds_name_existing_lines;
mod feeds_never_loops;
mod feeds_stays_in_one_factory;
mod held_by_the_line_that_takes_it;
mod lines_taking_work_item;
mod ore_has_a_reason;
mod priority_lists_main_labels_once;
#[path = "../../../config/tests/invariants/readable_floor_configuration.rs"]
mod readable_floor_configuration;
mod small_feeding_configurations;
mod small_floor_configurations;
mod small_work_items;
#[path = "../../../config/tests/invariants/sound_floor_configuration.rs"]
mod sound_floor_configuration;
