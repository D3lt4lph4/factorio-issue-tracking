//! The invariants of the model (`model/model.toml`) about the configuration alone, one per file, each checked on every
//! small floor configuration the checks accept.
//! It must not contain hand-picked cases, and an invariant is stated without calling the function it protects.

mod accepted_floor_configurations;
mod checks_apply_to_existing_lines;
mod every_line_has_a_main_label;
mod every_sequence;
mod factories_told_apart;
mod lines_and_factories_match;
mod one_place_per_label_in_a_line;
mod ore_lies_in_existing_factory;
mod readable_floor_configuration;
mod restrictions_name_listed_clients;
mod small_check_configurations;
mod small_factory_configurations;
mod small_label_use_configurations;
mod small_line_factory_configurations;
mod small_main_label_configurations;
mod small_ore_configurations;
mod small_restriction_configurations;
mod sound_floor_configuration;
