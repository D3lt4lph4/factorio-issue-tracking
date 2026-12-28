use factory_domain::aggregates::floor_configuration::client::Client;
use factory_domain::aggregates::floor_configuration::line_only::LineOnly;
use factory_domain::computed::floor_plan::FloorConfiguration;
use factory_domain::computed::floor_plan::line_plan::Line;

use crate::accepted_floor_configurations::check_on_accepted_floor_configurations;
use crate::readable_floor_configuration::readable_floor_configuration;
use crate::small_restriction_configurations::every_small_restriction_configuration;

#[test]
fn a_line_restricted_to_a_client_names_one_that_is_listed() {
    check_on_accepted_floor_configurations(
        "restrictions name listed clients",
        every_small_restriction_configuration(),
        |floor_configuration: &FloorConfiguration| {
            let restricting_client_keys: Vec<&String> = floor_configuration
                .lines
                .iter()
                .filter_map(|line: &Line| line.only.as_ref())
                .filter_map(|line_only: &LineOnly| line_only.client.as_ref())
                .collect();
            for client_key in &restricting_client_keys {
                assert_is_listed(floor_configuration, client_key);
            }
            restricting_client_keys.len()
        },
    );
}

fn assert_is_listed(floor_configuration: &FloorConfiguration, client_key: &str) {
    assert!(
        floor_configuration
            .clients
            .iter()
            .any(|client: &Client| client.key == client_key),
        "a line is restricted to the client {client_key:?}, which is not listed\n{}",
        readable_floor_configuration(floor_configuration)
    );
}
