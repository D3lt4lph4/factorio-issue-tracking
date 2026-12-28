//! The invariants of the model (`model/model.toml`) about the configuration and the floor, one per file, each checked on every
//! case of a small size: every small floor configuration the checks accept, with every small work item where one is concerned.
//! It must not contain hand-picked cases, and an invariant is stated without calling the function it protects.

mod accepted_floor_configurations;
mod at_most_one_line;
mod checks_apply_to_existing_lines;
mod every_line_has_a_main_label;
mod every_sequence;
mod exactly_one_place;
mod factories_told_apart;
mod feeds_name_existing_lines;
mod feeds_never_loops;
mod feeds_stays_in_one_factory;
mod held_by_the_line_that_takes_it;
mod lines_and_factories_match;
mod lines_taking_work_item;
mod one_place_per_label_in_a_line;
mod ore_has_a_reason;
mod ore_lies_in_existing_factory;
mod priority_lists_main_labels_once;
mod readable_floor_configuration;
mod restrictions_name_listed_clients;
mod small_check_configurations;
mod small_factory_configurations;
mod small_feeding_configurations;
mod small_floor_configurations;
mod small_label_use_configurations;
mod small_line_factory_configurations;
mod small_main_label_configurations;
mod small_ore_configurations;
mod small_restriction_configurations;
mod small_work_items;
mod sound_floor_configuration;
