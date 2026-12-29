//! The machine the program runs on: the file `factory.yaml` it is given, its clock and its pauses.
//! It must not contain the form or the checks of a configuration, nor database, GitLab or HTTP code.

pub mod factory_yaml_file;
pub mod system_clock;
pub mod system_pause;
