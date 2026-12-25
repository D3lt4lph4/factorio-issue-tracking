use std::path::Path;

use factory_domain::factory::Factory;

use crate::error::ConfigError;
use crate::factory_file::FactoryFile;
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
pub fn load_factory(path: &Path) -> Result<Factory, ConfigError> {
    let text = std::fs::read_to_string(path).map_err(|source| ConfigError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    parse_factory(&text)
}

/// Parses and validates configuration text.
pub fn parse_factory(text: &str) -> Result<Factory, ConfigError> {
    let factory_file: FactoryFile = serde_yaml_ng::from_str(text)?;
    let gitlab = validate_gitlab_scope(&factory_file.gitlab)?;
    let feature_source = validate_feature_source(&factory_file.features)?;
    if factory_file.lines.is_empty() {
        return Err(ConfigError::NoLines);
    }
    let lines = factory_file
        .lines
        .iter()
        .map(|(line_key, line_file)| validate_line(line_key, line_file))
        .collect::<Result<Vec<_>, _>>()?;
    let clients = validate_clients(&factory_file.clients)?;
    validate_line_clients(&lines, &clients)?;
    validate_labels(&lines)?;
    validate_categories(&lines)?;
    validate_feeds(&lines)?;
    validate_train_lines(&lines)?;
    let checks = validate_checks(&factory_file.checks, &lines)?;
    Ok(Factory {
        gitlab,
        feature_source,
        lines,
        checks,
        ore: factory_file.ore,
        clients,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn minimal_configuration_loads() {
        let factory = parse_factory(MINIMAL).unwrap();
        assert_eq!(factory.lines.len(), 1);
    }

    #[test]
    fn configuration_without_lines_is_rejected() {
        let error = parse_factory("features:\n  source: epic\nlines: {}\n").unwrap_err();
        assert!(matches!(error, ConfigError::NoLines));
    }

    #[test]
    fn the_gitlab_section_is_optional_and_read_when_present() {
        assert_eq!(parse_factory(MINIMAL).unwrap().gitlab.groups.len(), 0);
        let text = format!(
            "gitlab:
  groups: [\"example-group\"]
  projects: [\"a/b\"]
{MINIMAL}"
        );
        let gitlab = parse_factory(&text).unwrap().gitlab;
        assert_eq!(gitlab.groups, ["example-group"]);
        assert_eq!(gitlab.projects, ["a/b"]);
    }

    #[test]
    fn an_unknown_gitlab_key_is_rejected() {
        let text = format!(
            "gitlab:
  group: [\"x\"]
{MINIMAL}"
        );
        assert!(parse_factory(&text).is_err());
    }

    #[test]
    fn categories_and_the_ore_are_read() {
        let text = format!(
            "ore: true\n{}",
            MINIMAL.replace(
                "    name: Development",
                "    name: Development\n    category: \"cat::dev\""
            )
        );
        let factory = parse_factory(&text).unwrap();
        assert_eq!(factory.lines[0].category.as_deref(), Some("cat::dev"));
        assert!(factory.ore);
        let plain = parse_factory(MINIMAL).unwrap();
        assert_eq!((plain.lines[0].category.clone(), plain.ore), (None, false));
    }

    #[test]
    fn the_same_category_on_two_lines_is_rejected() {
        let text = r#"
features: { source: epic }
lines:
  spec: { name: S, category: "cat::dev", steps: [{ name: S, label: "s::s", places: 1, expected_days: 1 }], feeds: dev }
  dev: { name: D, category: "cat::dev", steps: [{ name: S, label: "d::s", places: 1, expected_days: 1 }], ends_at: done }
"#;
        let error = parse_factory(text).unwrap_err();
        assert!(matches!(error, ConfigError::DuplicateCategory { .. }));
    }

    #[test]
    fn line_order_of_the_file_is_kept() {
        let text = r#"
features: { source: parent }
lines:
  zeta: { name: Z, steps: [{ name: S, label: "z::s", places: 1, expected_days: 1 }], feeds: alpha }
  alpha: { name: A, steps: [{ name: S, label: "a::s", places: 1, expected_days: 1 }], ends_at: done }
"#;
        let keys: Vec<_> = parse_factory(text)
            .unwrap()
            .lines
            .into_iter()
            .map(|line| line.key)
            .collect();
        assert_eq!(keys, ["zeta", "alpha"]);
    }

    #[test]
    fn a_missing_file_names_its_path() {
        let error = load_factory(Path::new("does-not-exist.yaml")).unwrap_err();
        assert!(error.to_string().contains("does-not-exist.yaml"));
    }

    #[test]
    fn the_repository_factory_yaml_loads() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../factory.yaml");
        let factory = load_factory(&path).unwrap();
        let keys: Vec<_> = factory.lines.iter().map(|line| line.key.as_str()).collect();
        assert_eq!(keys, ["functional", "technical", "bugs", "development"]);
        let storage = factory.lines[3].storage.as_ref().unwrap();
        assert_eq!(
            (storage.label.as_str(), storage.capacity),
            ("dev::backlog", Some(150))
        );
    }

    #[test]
    fn a_storage_is_read_and_its_unknown_fields_are_rejected() {
        let with_storage = MINIMAL.replace(
            "    ends_at: released",
            "    storage: { name: Backlog, label: \"dev::backlog\" }
    ends_at: released",
        );
        let storage = parse_factory(&with_storage).unwrap().lines[0]
            .storage
            .clone()
            .unwrap();
        assert_eq!(storage.name, "Backlog");
        let unknown = with_storage.replace("label:", "size: 3, label:");
        assert!(parse_factory(&unknown).is_err());
    }

    #[test]
    fn a_storage_label_used_by_a_step_is_rejected() {
        let text = MINIMAL.replace(
            "    ends_at: released",
            "    storage: { name: Backlog, label: \"dev::doing\" }
    ends_at: released",
        );
        let error = parse_factory(&text).unwrap_err();
        assert!(matches!(error, ConfigError::DuplicateLabel { .. }));
    }

    #[test]
    fn the_parked_tanks_of_a_line_are_read_in_the_order_of_the_file_and_a_line_without_any_has_none()
     {
        assert!(parse_factory(MINIMAL).unwrap().lines[0].parked.is_empty());
        let with_parked = MINIMAL.replace(
            "    ends_at: released",
            "    parked:
      - { name: Out of scope, label: \"dev::out-of-scope\" }
      - { name: Waiting for the client, label: \"waiting::client\" }
    ends_at: released",
        );
        let parked = parse_factory(&with_parked).unwrap().lines[0].parked.clone();
        let tank = |name: &str, label: &str| factory_domain::line::ParkedTank {
            name: name.to_string(),
            label: label.to_string(),
        };
        assert_eq!(
            parked,
            vec![
                tank("Out of scope", "dev::out-of-scope"),
                tank("Waiting for the client", "waiting::client"),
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
        let error = parse_factory(&text).unwrap_err();
        assert!(matches!(error, ConfigError::DuplicateLabel { .. }));
        assert!(
            error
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
        let error = parse_factory(&text).unwrap_err();
        assert!(matches!(error, ConfigError::DuplicateLabel { .. }));
        assert!(
            error
                .to_string()
                .contains("parked tank `Out of scope` of line `development`")
        );
    }

    #[test]
    fn lines_told_apart_may_share_a_parked_label_unless_the_earlier_takes_every_work_item() {
        let parked = r#"parked: [{ name: Stale, label: "support::stale" }], steps:"#;
        let shared = belts().replace("steps:", parked);
        let factory = parse_factory(&shared).unwrap();
        assert!(factory.lines.iter().all(|line| !line.parked.is_empty()));
        // The shared belt first: it takes every work item, the two after it could never park one.
        let shared_first = shared.replace("  haropa-email:", "  first: { name: F, category: \"cat::support\", parked: [{ name: Stale, label: \"support::stale\" }], steps: [{ name: Other, label: \"support::other\", places: 1, expected_days: 1 }], ends_at: resolved }\n  haropa-email:");
        let error = parse_factory(&shared_first).unwrap_err();
        assert!(matches!(error, ConfigError::DuplicateLabel { .. }));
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
    fn the_clients_and_what_a_line_is_only_for_are_read() {
        use factory_domain::client::Client;
        use factory_domain::line::LineOnly;

        let factory = parse_factory(&belts()).unwrap();
        assert_eq!(
            factory.clients,
            vec![Client {
                key: "haropa".to_string(),
                name: "Haropa".to_string(),
                label: Some("Haropa".to_string()),
                projects: vec!["acme/clients/haropa".to_string()],
            }]
        );
        let only: Vec<Option<LineOnly>> = factory.lines.into_iter().map(|line| line.only).collect();
        let haropa = Some("haropa".to_string());
        assert_eq!(
            only,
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
        assert!(parse_factory(MINIMAL).unwrap().clients.is_empty());
    }

    #[test]
    fn a_line_only_for_work_items_of_no_other_category_is_read() {
        let text = r#"
features: { source: epic }
lines:
  bugs: { name: Bugs, category: "kind::bug", only: { no_other_category: true }, steps: [{ name: Analyze, label: "bug::analyze", places: 1, expected_days: 1 }], ends_at: analyzed }
  dev: { name: Dev, category: "cat::dev", steps: [{ name: Doing, label: "dev::doing", places: 1, expected_days: 1 }], ends_at: released }
"#;
        let factory = parse_factory(text).unwrap();
        assert_eq!(
            factory.lines[0].only,
            Some(factory_domain::line::LineOnly {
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
        assert!(parse_factory(text).is_ok());
    }

    #[test]
    fn a_line_only_for_a_client_that_is_not_listed_is_rejected() {
        let text = belts().replace("only: { client: haropa },", "only: { client: rouen },");
        let error = parse_factory(&text).unwrap_err();
        assert!(matches!(error, ConfigError::UnknownClient { .. }));
        assert!(error.to_string().contains("`haropa`") && error.to_string().contains("`rouen`"));
    }

    #[test]
    fn a_client_with_neither_a_label_nor_a_project_is_rejected() {
        let text = belts().replace(
            r#"{ name: Haropa, label: "Haropa", projects: ["acme/clients/haropa"] }"#,
            "{ name: Haropa }",
        );
        let error = parse_factory(&text).unwrap_err();
        assert!(matches!(
            error,
            ConfigError::ClientWithoutLabelOrProject { .. }
        ));
    }

    #[test]
    fn two_lines_sharing_a_label_are_rejected_when_the_earlier_takes_every_work_item() {
        let text = belts().replace("only: { client: haropa },", "");
        let error = parse_factory(&text).unwrap_err();
        assert!(matches!(
            error,
            ConfigError::DuplicateLabel { .. } | ConfigError::DuplicateCategory { .. }
        ));
    }

    #[test]
    fn what_a_line_ships_by_is_read_and_is_the_rocket_when_left_out() {
        use factory_domain::line::Shipping;

        let by_train = MINIMAL.replace(
            "    ends_at: released",
            "    ends_at: released\n    ships_by: train",
        );
        assert_eq!(
            parse_factory(&by_train).unwrap().lines[0].ships_by,
            Shipping::Train
        );
        assert_eq!(
            parse_factory(MINIMAL).unwrap().lines[0].ships_by,
            Shipping::Rocket
        );
    }

    #[test]
    fn an_unknown_way_of_shipping_is_rejected() {
        let text = MINIMAL.replace(
            "    ends_at: released",
            "    ends_at: released\n    ships_by: boat",
        );
        let error = parse_factory(&text).unwrap_err();
        assert!(matches!(error, ConfigError::UnknownShipping { .. }));
        assert!(
            error.to_string().contains("`development`") && error.to_string().contains("`boat`")
        );
    }

    #[test]
    fn the_group_of_a_line_is_read() {
        let grouped = MINIMAL.replace(
            "    ends_at: released",
            "    ends_at: released\n    group: From us",
        );
        assert_eq!(
            parse_factory(&grouped).unwrap().lines[0].group.as_deref(),
            Some("From us")
        );
        assert_eq!(parse_factory(MINIMAL).unwrap().lines[0].group, None);
    }

    #[test]
    fn a_line_shipping_by_train_that_another_line_feeds_is_rejected() {
        let text = r#"
features: { source: epic }
lines:
  spec: { name: S, steps: [{ name: S, label: "s::s", places: 1, expected_days: 1 }], feeds: support }
  support: { name: D, steps: [{ name: S, label: "d::s", places: 1, expected_days: 1 }], ends_at: done, ships_by: train }
"#;
        let error = parse_factory(text).unwrap_err();
        assert!(matches!(error, ConfigError::TrainLineIsFed { .. }));
        assert!(error.to_string().contains("`support`") && error.to_string().contains("`spec`"));
    }

    #[test]
    fn a_line_shipping_by_train_with_exits_is_rejected() {
        let text = MINIMAL.replace(
            "    ends_at: released",
            "    exits: [{ name: Dropped, label: \"dev::dropped\" }]\n    ends_at: released\n    ships_by: train",
        );
        let error = parse_factory(&text).unwrap_err();
        assert!(matches!(error, ConfigError::TrainLineWithExits { .. }));
    }

    #[test]
    fn which_way_a_column_flows_is_read_and_is_down_when_left_out() {
        use factory_domain::line::ColumnFlow;

        let by_train = MINIMAL.replace(
            "    ends_at: released",
            "    ends_at: released\n    ships_by: train",
        );
        assert_eq!(
            parse_factory(&by_train).unwrap().lines[0].flows,
            ColumnFlow::Down
        );
        let up = format!("{by_train}    flows: up\n");
        assert_eq!(parse_factory(&up).unwrap().lines[0].flows, ColumnFlow::Up);
    }

    #[test]
    fn an_unknown_flow_and_a_flow_on_a_line_not_shipping_by_train_are_rejected() {
        let sideways = MINIMAL.replace(
            "    ends_at: released",
            "    ends_at: released\n    ships_by: train\n    flows: sideways",
        );
        let error = parse_factory(&sideways).unwrap_err();
        assert!(matches!(error, ConfigError::UnknownFlow { .. }));
        assert!(error.to_string().contains("`sideways`"));

        let by_rocket = MINIMAL.replace(
            "    ends_at: released",
            "    ends_at: released\n    flows: up",
        );
        let error = parse_factory(&by_rocket).unwrap_err();
        assert!(matches!(error, ConfigError::FlowsWithoutTrain { .. }));
    }
}
