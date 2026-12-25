use std::path::Path;

use factory_domain::floor_configuration::FloorConfiguration;

use crate::error::ConfigError;
use crate::floor_configuration_file::FloorConfigurationFile;
use crate::validate_categories::validate_categories;
use crate::validate_checks::validate_checks;
use crate::validate_clients::{validate_clients, validate_line_clients};
use crate::validate_feature_source::validate_feature_source;
use crate::validate_feeds::validate_feeds;
use crate::validate_gitlab_scope::validate_gitlab_scope;
use crate::validate_labels::validate_labels;
use crate::validate_line::validate_line;
use crate::validate_train_lines::validate_train_lines;

/// Reads and validates the configuration file at `path`.
pub fn load_floor_configuration(path: &Path) -> Result<FloorConfiguration, ConfigError> {
    let text = std::fs::read_to_string(path).map_err(|source| ConfigError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    parse_floor_configuration(&text)
}

/// Parses and validates configuration text.
pub fn parse_floor_configuration(text: &str) -> Result<FloorConfiguration, ConfigError> {
    let floor_configuration_file: FloorConfigurationFile = serde_yaml_ng::from_str(text)?;
    let gitlab = validate_gitlab_scope(&floor_configuration_file.gitlab)?;
    let feature_source = validate_feature_source(&floor_configuration_file.features)?;
    if floor_configuration_file.lines.is_empty() {
        return Err(ConfigError::NoLines);
    }
    let lines = floor_configuration_file
        .lines
        .iter()
        .map(|(line_key, line_file)| validate_line(line_key, line_file))
        .collect::<Result<Vec<_>, _>>()?;
    let clients = validate_clients(&floor_configuration_file.clients)?;
    validate_line_clients(&lines, &clients)?;
    validate_labels(&lines)?;
    validate_categories(&lines)?;
    validate_feeds(&lines)?;
    validate_train_lines(&lines)?;
    let checks = validate_checks(&floor_configuration_file.checks, &lines)?;
    Ok(FloorConfiguration {
        gitlab,
        feature_source,
        lines,
        checks,
        ore: floor_configuration_file.ore,
        clients,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use factory_domain::client::Client;
    use factory_domain::line::{ColumnFlow, LineOnly, ParkedTank, Shipping};

    const MINIMAL: &str = r#"
features:
  source: epic
lines:
  development:
    name: Development
    steps:
      - { name: Doing, label: "dev::doing", places: 1, expected_days: 1 }
    ends_at: released
"#;

    #[test]
    fn a_configuration_of_one_line_with_one_step_loads() {
        let floor_configuration = parse_floor_configuration(MINIMAL).unwrap();
        assert_eq!(floor_configuration.lines.len(), 1);
    }

    #[test]
    fn a_configuration_without_lines_is_rejected() {
        let config_error =
            parse_floor_configuration("features:\n  source: epic\nlines: {}\n").unwrap_err();
        assert!(matches!(config_error, ConfigError::NoLines));
    }

    #[test]
    fn a_configuration_without_a_gitlab_section_reads_no_group() {
        assert_eq!(
            parse_floor_configuration(MINIMAL)
                .unwrap()
                .gitlab
                .groups
                .len(),
            0
        );
    }

    #[test]
    fn the_gitlab_section_tells_what_is_read() {
        let text = format!(
            "gitlab:
  groups: [\"example-group\"]
  projects: [\"a/b\"]
{MINIMAL}"
        );
        let gitlab_scope = parse_floor_configuration(&text).unwrap().gitlab;
        assert_eq!(gitlab_scope.groups, ["example-group"]);
        assert_eq!(gitlab_scope.projects, ["a/b"]);
    }

    #[test]
    fn an_unknown_gitlab_key_is_rejected() {
        let text = format!(
            "gitlab:
  group: [\"x\"]
{MINIMAL}"
        );
        assert!(parse_floor_configuration(&text).is_err());
    }

    #[test]
    fn the_category_of_a_line_is_read() {
        let text = MINIMAL.replace(
            "    name: Development",
            "    name: Development\n    category: \"cat::dev\"",
        );
        let floor_configuration = parse_floor_configuration(&text).unwrap();
        assert_eq!(
            floor_configuration.lines[0].category.as_deref(),
            Some("cat::dev")
        );
        assert_eq!(
            parse_floor_configuration(MINIMAL).unwrap().lines[0].category,
            None
        );
    }

    #[test]
    fn the_ore_is_shown_only_when_asked_for() {
        assert!(
            parse_floor_configuration(&format!("ore: true\n{MINIMAL}"))
                .unwrap()
                .ore
        );
        assert!(!parse_floor_configuration(MINIMAL).unwrap().ore);
    }

    #[test]
    fn the_same_category_on_two_lines_is_rejected() {
        let text = r#"
features: { source: epic }
lines:
  spec: { name: S, category: "cat::dev", steps: [{ name: S, label: "s::s", places: 1, expected_days: 1 }], feeds: dev }
  dev: { name: D, category: "cat::dev", steps: [{ name: S, label: "d::s", places: 1, expected_days: 1 }], ends_at: done }
"#;
        let config_error = parse_floor_configuration(text).unwrap_err();
        assert!(matches!(
            config_error,
            ConfigError::DuplicateCategory { .. }
        ));
    }

    #[test]
    fn the_lines_keep_the_order_of_the_file() {
        let text = r#"
features: { source: parent }
lines:
  zeta: { name: Z, steps: [{ name: S, label: "z::s", places: 1, expected_days: 1 }], feeds: alpha }
  alpha: { name: A, steps: [{ name: S, label: "a::s", places: 1, expected_days: 1 }], ends_at: done }
"#;
        let line_keys: Vec<_> = parse_floor_configuration(text)
            .unwrap()
            .lines
            .into_iter()
            .map(|line| line.key)
            .collect();
        assert_eq!(line_keys, ["zeta", "alpha"]);
    }

    #[test]
    fn a_missing_file_names_its_path() {
        let config_error = load_floor_configuration(Path::new("does-not-exist.yaml")).unwrap_err();
        assert!(config_error.to_string().contains("does-not-exist.yaml"));
    }

    #[test]
    fn the_repository_floor_configuration_yaml_loads() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../factory.yaml");
        let floor_configuration = load_floor_configuration(&path).unwrap();
        let line_keys: Vec<_> = floor_configuration
            .lines
            .iter()
            .map(|line| line.key.as_str())
            .collect();
        assert_eq!(
            line_keys,
            ["functional", "technical", "bugs", "development"]
        );
        let storage = floor_configuration.lines[3].storage.as_ref().unwrap();
        assert_eq!(
            (storage.label.as_str(), storage.capacity),
            ("dev::backlog", Some(150))
        );
    }

    fn minimal_with_storage() -> String {
        MINIMAL.replace(
            "    ends_at: released",
            "    storage: { name: Backlog, label: \"dev::backlog\" }
    ends_at: released",
        )
    }

    #[test]
    fn the_storage_of_a_line_is_read() {
        let floor_configuration = parse_floor_configuration(&minimal_with_storage()).unwrap();
        let storage = floor_configuration.lines[0].storage.as_ref().unwrap();
        assert_eq!(storage.name, "Backlog");
    }

    #[test]
    fn an_unknown_storage_field_is_rejected() {
        let text = minimal_with_storage().replace("label:", "size: 3, label:");
        assert!(parse_floor_configuration(&text).is_err());
    }

    #[test]
    fn a_storage_label_used_by_a_step_is_rejected() {
        let text = MINIMAL.replace(
            "    ends_at: released",
            "    storage: { name: Backlog, label: \"dev::doing\" }
    ends_at: released",
        );
        let config_error = parse_floor_configuration(&text).unwrap_err();
        assert!(matches!(config_error, ConfigError::DuplicateLabel { .. }));
    }

    #[test]
    fn a_line_naming_no_parked_tank_has_none() {
        assert!(
            parse_floor_configuration(MINIMAL).unwrap().lines[0]
                .parked
                .is_empty()
        );
    }

    #[test]
    fn the_parked_tanks_of_a_line_keep_the_order_of_the_file() {
        let with_parked = MINIMAL.replace(
            "    ends_at: released",
            "    parked:
      - { name: Out of scope, label: \"dev::out-of-scope\" }
      - { name: Waiting for the client, label: \"waiting::client\" }
    ends_at: released",
        );
        assert_eq!(
            parse_floor_configuration(&with_parked).unwrap().lines[0].parked,
            vec![
                ParkedTank {
                    name: "Out of scope".to_string(),
                    label: "dev::out-of-scope".to_string(),
                },
                ParkedTank {
                    name: "Waiting for the client".to_string(),
                    label: "waiting::client".to_string(),
                },
            ]
        );
    }

    #[test]
    fn two_parked_tanks_of_a_line_with_the_same_label_are_rejected() {
        let text = MINIMAL.replace(
            "    ends_at: released",
            "    parked:
      - { name: Out of scope, label: \"dev::later\" }
      - { name: Waiting, label: \"dev::later\" }
    ends_at: released",
        );
        let config_error = parse_floor_configuration(&text).unwrap_err();
        assert!(matches!(config_error, ConfigError::DuplicateLabel { .. }));
        assert!(
            config_error
                .to_string()
                .contains("parked tank `Waiting` of line `development`")
        );
    }

    #[test]
    fn a_parked_label_used_by_a_step_of_the_line_is_rejected() {
        let text = MINIMAL.replace(
            "    ends_at: released",
            "    parked: [{ name: Out of scope, label: \"dev::doing\" }]
    ends_at: released",
        );
        let config_error = parse_floor_configuration(&text).unwrap_err();
        assert!(matches!(config_error, ConfigError::DuplicateLabel { .. }));
        assert!(
            config_error
                .to_string()
                .contains("parked tank `Out of scope` of line `development`")
        );
    }

    #[test]
    fn lines_told_apart_may_share_a_parked_label_unless_the_earlier_takes_every_work_item() {
        let parked = r#"parked: [{ name: Stale, label: "support::stale" }], steps:"#;
        let shared = belts().replace("steps:", parked);
        let floor_configuration = parse_floor_configuration(&shared).unwrap();
        assert!(
            floor_configuration
                .lines
                .iter()
                .all(|line| !line.parked.is_empty())
        );
        // The shared belt first: it takes every work item, the two after it could never park one.
        let shared_first = shared.replace("  haropa-email:", "  first: { name: F, category: \"cat::support\", parked: [{ name: Stale, label: \"support::stale\" }], steps: [{ name: Other, label: \"support::other\", places: 1, expected_days: 1 }], ends_at: resolved }\n  haropa-email:");
        let config_error = parse_floor_configuration(&shared_first).unwrap_err();
        assert!(matches!(config_error, ConfigError::DuplicateLabel { .. }));
    }

    const STEP: &str = r#"steps: [{ name: Doing, label: "support::doing", places: 1, expected_days: 1 }], ends_at: resolved"#;

    /// Three support belts sharing a category and a step: Haropa by e-mail, Haropa, everything else.
    fn belts() -> String {
        format!(
            r#"
features: {{ source: epic }}
clients:
  haropa: {{ name: Haropa, label: "Haropa", projects: ["acme/clients/haropa"] }}
lines:
  haropa-email: {{ name: E, category: "cat::support", only: {{ client: haropa, by_email: true }}, {STEP} }}
  haropa: {{ name: H, category: "cat::support", only: {{ client: haropa }}, {STEP} }}
  support: {{ name: S, category: "cat::support", {STEP} }}
"#
        )
    }

    #[test]
    fn the_clients_are_read() {
        assert_eq!(
            parse_floor_configuration(&belts()).unwrap().clients,
            vec![Client {
                key: "haropa".to_string(),
                name: "Haropa".to_string(),
                label: Some("Haropa".to_string()),
                projects: vec!["acme/clients/haropa".to_string()],
            }]
        );
        assert!(
            parse_floor_configuration(MINIMAL)
                .unwrap()
                .clients
                .is_empty()
        );
    }

    #[test]
    fn what_a_line_is_only_for_is_read() {
        let lines = parse_floor_configuration(&belts()).unwrap().lines;
        let line_onlys: Vec<Option<LineOnly>> = lines.into_iter().map(|line| line.only).collect();
        let haropa = Some("haropa".to_string());
        assert_eq!(
            line_onlys,
            vec![
                Some(LineOnly {
                    client: haropa.clone(),
                    by_email: Some(true),
                    no_other_category: false,
                }),
                Some(LineOnly {
                    client: haropa,
                    by_email: None,
                    no_other_category: false,
                }),
                None,
            ]
        );
    }

    #[test]
    fn a_line_only_for_work_items_of_no_other_category_is_read() {
        let text = r#"
features: { source: epic }
lines:
  bugs: { name: Bugs, category: "kind::bug", only: { no_other_category: true }, steps: [{ name: Analyze, label: "bug::analyze", places: 1, expected_days: 1 }], ends_at: analyzed }
  dev: { name: Dev, category: "cat::dev", steps: [{ name: Doing, label: "dev::doing", places: 1, expected_days: 1 }], ends_at: released }
"#;
        let floor_configuration = parse_floor_configuration(text).unwrap();
        assert_eq!(
            floor_configuration.lines[0].only,
            Some(LineOnly {
                client: None,
                by_email: None,
                no_other_category: true,
            })
        );
    }

    #[test]
    fn lines_naming_different_categories_may_share_a_step_label() {
        let text = r#"
features: { source: epic }
lines:
  dev: { name: Dev, category: "cat::dev", steps: [{ name: Go prod, label: "dev::go-prod", places: 1, expected_days: 1 }], ends_at: released }
  support: { name: Support, category: "cat::support", steps: [{ name: Doing, label: "support::doing", places: 1, expected_days: 1 }, { name: Go prod, label: "dev::go-prod", places: 1, expected_days: 1 }], ends_at: resolved }
"#;
        assert!(parse_floor_configuration(text).is_ok());
    }

    #[test]
    fn a_line_only_for_a_client_that_is_not_listed_is_rejected() {
        let text = belts().replace("only: { client: haropa },", "only: { client: rouen },");
        let config_error = parse_floor_configuration(&text).unwrap_err();
        assert!(matches!(config_error, ConfigError::UnknownClient { .. }));
        assert!(
            config_error.to_string().contains("`haropa`")
                && config_error.to_string().contains("`rouen`")
        );
    }

    #[test]
    fn a_client_with_neither_a_label_nor_a_project_is_rejected() {
        let text = belts().replace(
            r#"{ name: Haropa, label: "Haropa", projects: ["acme/clients/haropa"] }"#,
            "{ name: Haropa }",
        );
        let config_error = parse_floor_configuration(&text).unwrap_err();
        assert!(matches!(
            config_error,
            ConfigError::ClientWithoutLabelOrProject { .. }
        ));
    }

    #[test]
    fn two_lines_sharing_a_label_are_rejected_when_the_earlier_takes_every_work_item() {
        let text = belts().replace("only: { client: haropa },", "");
        let config_error = parse_floor_configuration(&text).unwrap_err();
        assert!(matches!(
            config_error,
            ConfigError::DuplicateLabel { .. } | ConfigError::DuplicateCategory { .. }
        ));
    }

    fn minimal_shipping_by_train() -> String {
        MINIMAL.replace(
            "    ends_at: released",
            "    ends_at: released\n    ships_by: train",
        )
    }

    #[test]
    fn a_line_ships_by_what_it_names() {
        let floor_configuration = parse_floor_configuration(&minimal_shipping_by_train()).unwrap();
        assert_eq!(floor_configuration.lines[0].ships_by, Shipping::Train);
    }

    #[test]
    fn a_line_naming_no_way_of_shipping_ships_by_rocket() {
        let floor_configuration = parse_floor_configuration(MINIMAL).unwrap();
        assert_eq!(floor_configuration.lines[0].ships_by, Shipping::Rocket);
    }

    #[test]
    fn an_unknown_way_of_shipping_is_rejected() {
        let text = MINIMAL.replace(
            "    ends_at: released",
            "    ends_at: released\n    ships_by: boat",
        );
        let config_error = parse_floor_configuration(&text).unwrap_err();
        assert!(matches!(config_error, ConfigError::UnknownShipping { .. }));
        assert!(
            config_error.to_string().contains("`development`")
                && config_error.to_string().contains("`boat`")
        );
    }

    #[test]
    fn the_group_of_a_line_is_read() {
        let grouped = MINIMAL.replace(
            "    ends_at: released",
            "    ends_at: released\n    group: From us",
        );
        assert_eq!(
            parse_floor_configuration(&grouped).unwrap().lines[0]
                .group
                .as_deref(),
            Some("From us")
        );
        assert_eq!(
            parse_floor_configuration(MINIMAL).unwrap().lines[0].group,
            None
        );
    }

    #[test]
    fn a_line_shipping_by_train_that_another_line_feeds_is_rejected() {
        let text = r#"
features: { source: epic }
lines:
  spec: { name: S, steps: [{ name: S, label: "s::s", places: 1, expected_days: 1 }], feeds: support }
  support: { name: D, steps: [{ name: S, label: "d::s", places: 1, expected_days: 1 }], ends_at: done, ships_by: train }
"#;
        let config_error = parse_floor_configuration(text).unwrap_err();
        assert!(matches!(config_error, ConfigError::TrainLineIsFed { .. }));
        assert!(
            config_error.to_string().contains("`support`")
                && config_error.to_string().contains("`spec`")
        );
    }

    #[test]
    fn a_line_shipping_by_train_with_exits_is_rejected() {
        let text = MINIMAL.replace(
            "    ends_at: released",
            "    exits: [{ name: Dropped, label: \"dev::dropped\" }]\n    ends_at: released\n    ships_by: train",
        );
        let config_error = parse_floor_configuration(&text).unwrap_err();
        assert!(matches!(
            config_error,
            ConfigError::TrainLineWithExits { .. }
        ));
    }

    #[test]
    fn a_column_naming_no_flow_flows_down() {
        let floor_configuration = parse_floor_configuration(&minimal_shipping_by_train()).unwrap();
        assert_eq!(floor_configuration.lines[0].flows, ColumnFlow::Down);
    }

    #[test]
    fn a_column_flows_the_way_it_names() {
        let text = format!("{}    flows: up\n", minimal_shipping_by_train());
        let floor_configuration = parse_floor_configuration(&text).unwrap();
        assert_eq!(floor_configuration.lines[0].flows, ColumnFlow::Up);
    }

    #[test]
    fn an_unknown_flow_is_rejected_naming_it() {
        let text = format!("{}    flows: sideways\n", minimal_shipping_by_train());
        let config_error = parse_floor_configuration(&text).unwrap_err();
        assert!(matches!(config_error, ConfigError::UnknownFlow { .. }));
        assert!(config_error.to_string().contains("`sideways`"));
    }

    #[test]
    fn a_flow_on_a_line_not_shipping_by_train_is_rejected() {
        let text = MINIMAL.replace(
            "    ends_at: released",
            "    ends_at: released\n    flows: up",
        );
        let config_error = parse_floor_configuration(&text).unwrap_err();
        assert!(matches!(
            config_error,
            ConfigError::FlowsWithoutTrain { .. }
        ));
    }
}
