use std::path::Path;

use factory_domain::floor_configuration::FloorConfiguration;

use crate::config_error::ConfigError;
use crate::earlier_keys_renamed::yaml_with_renamed_keys;
use crate::validate_floor_configuration::validate_floor_configuration;
use crate::written_floor_configuration::WrittenFloorConfiguration;

/// The configuration the file at `path` writes, not checked.
pub fn load_written_floor_configuration(
    path: &Path,
) -> Result<WrittenFloorConfiguration, ConfigError> {
    let text: String =
        std::fs::read_to_string(path).map_err(|source: std::io::Error| ConfigError::Read {
            path: path.to_path_buf(),
            source,
        })?;
    written_in_yaml(&text)
}

/// The configuration written in the text of a `factory.yaml`, that of an earlier version with other keys included.
fn written_in_yaml(text: &str) -> Result<WrittenFloorConfiguration, ConfigError> {
    let Some(text_with_renamed_keys): Option<String> = yaml_with_renamed_keys(text) else {
        return Ok(serde_yaml_ng::from_str(text)?);
    };
    serde_yaml_ng::from_str(&text_with_renamed_keys).map_err(ConfigError::ParseWithRenamedKeys)
}

/// Reads and validates the configuration file at `path`.
pub fn load_floor_configuration(path: &Path) -> Result<FloorConfiguration, ConfigError> {
    let written_floor_configuration: WrittenFloorConfiguration =
        load_written_floor_configuration(path)?;
    validate_floor_configuration(&written_floor_configuration).map_err(ConfigError::Faulty)
}

/// Parses and validates configuration text.
pub fn parse_floor_configuration(text: &str) -> Result<FloorConfiguration, ConfigError> {
    let written_floor_configuration: WrittenFloorConfiguration = written_in_yaml(text)?;
    validate_floor_configuration(&written_floor_configuration).map_err(ConfigError::Faulty)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::configuration_fault::ConfigurationFault;
    use crate::placed_fault::PlacedFault;
    use crate::test_refused_configuration::RefusedConfiguration;
    use factory_domain::client::Client;
    use factory_domain::factory::Factory;
    use factory_domain::factory_flow::FactoryFlow;
    use factory_domain::gitlab_scope::GitlabScope;
    use factory_domain::label::Label;
    use factory_domain::line::{Line, LineOnly, ParkedTank, Shipping};
    use factory_domain::storage::Storage;
    use factory_domain::zone::Zone;
    use std::fmt;
    use std::path::PathBuf;

    const MINIMAL_DOCUMENT: &str = r#"
features:
  source: epic
factories: [{ name: Main, zone: A1 }]
lines:
  development:
    name: Development
    factory: Main
    main_label: "cat::dev"
    steps:
      - { name: Doing, label: "dev::doing", place_count: 1, expected_days: 1 }
    ends_at: released
"#;

    /// A line of the factory `Main` as the file writes it, with the one step `Doing`. Its main label is `cat::` and its key,
    /// unless another is given.
    struct LineText {
        line_key: &'static str,
        main_label: String,
        step_label: String,
        /// The keys of the line beside its name, its factory, its main label and its steps.
        other_keys: &'static str,
    }

    /// The step is labelled after the line, for example `support::doing`.
    fn line_text(line_key: &'static str, other_keys: &'static str) -> LineText {
        LineText {
            line_key,
            main_label: format!("cat::{line_key}"),
            step_label: format!("{line_key}::doing"),
            other_keys,
        }
    }

    impl LineText {
        fn of_main_label(self, main_label: &str) -> Self {
            Self {
                main_label: main_label.to_string(),
                ..self
            }
        }

        fn with_step_label(self, step_label: &str) -> Self {
            Self {
                step_label: step_label.to_string(),
                ..self
            }
        }
    }

    impl fmt::Display for LineText {
        fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            let Self {
                line_key,
                main_label,
                step_label,
                other_keys,
            }: &Self = self;
            writeln!(
                formatter,
                "  {line_key}: {{ name: {line_key}, factory: Main, main_label: \"{main_label}\", {other_keys}, steps: [{{ name: Doing, label: \"{step_label}\", place_count: 1, expected_days: 1 }}] }}"
            )
        }
    }

    /// The configuration of these lines, in the order given, with nothing optional beside them.
    fn document_of_lines(line_texts: &[LineText]) -> String {
        let lines_section: String = line_texts.iter().map(ToString::to_string).collect();
        format!(
            "features: {{ source: epic }}\nfactories: [{{ name: Main, zone: A1 }}]\nlines:\n{lines_section}"
        )
    }

    #[test]
    fn a_configuration_of_one_line_with_one_step_loads() {
        let floor_configuration: FloorConfiguration =
            parse_floor_configuration(MINIMAL_DOCUMENT).unwrap();
        assert_eq!(floor_configuration.lines.len(), 1);
    }

    #[test]
    fn a_configuration_without_lines_is_rejected() {
        let configuration_fault: ConfigurationFault = parse_floor_configuration(
            "features: { source: epic }\nfactories: [{ name: Main, zone: A1 }]\nlines: {}\n",
        )
        .only_fault();
        assert!(matches!(configuration_fault, ConfigurationFault::NoLines));
    }

    #[test]
    fn a_configuration_without_a_gitlab_section_reads_no_group() {
        assert_eq!(
            parse_floor_configuration(MINIMAL_DOCUMENT)
                .unwrap()
                .gitlab
                .groups
                .len(),
            0
        );
    }

    #[test]
    fn the_groups_and_projects_of_the_gitlab_section_are_read() {
        let text: String = format!(
            "gitlab:
  groups: [\"example-group\"]
  projects: [\"acme/website\"]
{MINIMAL_DOCUMENT}"
        );
        let gitlab_scope: GitlabScope = parse_floor_configuration(&text).unwrap().gitlab;
        assert_eq!(gitlab_scope.groups, ["example-group"]);
        assert_eq!(gitlab_scope.projects, ["acme/website"]);
    }

    #[test]
    fn an_unknown_gitlab_key_is_rejected() {
        let text: String = format!(
            "gitlab:
  group: [\"example-group\"]
{MINIMAL_DOCUMENT}"
        );
        assert!(parse_floor_configuration(&text).is_err());
    }

    #[test]
    fn the_main_label_of_a_line_is_read() {
        assert_eq!(
            parse_floor_configuration(MINIMAL_DOCUMENT).unwrap().lines[0].main_label,
            Label::from("cat::dev")
        );
    }

    #[test]
    fn a_file_naming_no_priority_between_main_labels_has_none() {
        assert!(
            parse_floor_configuration(MINIMAL_DOCUMENT)
                .unwrap()
                .main_label_priority
                .is_empty()
        );
    }

    #[test]
    fn the_priority_between_main_labels_keeps_the_order_of_the_file() {
        let lines_text: String = document_of_lines(&[
            line_text("dev", "ends_at: released"),
            line_text("support", "ends_at: resolved"),
        ]);
        let text: String =
            format!("main_label_priority: [\"cat::support\", \"cat::dev\"]\n{lines_text}");
        assert_eq!(
            parse_floor_configuration(&text)
                .unwrap()
                .main_label_priority,
            [Label::from("cat::support"), Label::from("cat::dev")]
        );
    }

    #[test]
    fn the_ore_is_shown_in_the_factory_the_file_names() {
        let text: String = format!("ore: {{ factory: Main }}\n{MINIMAL_DOCUMENT}");
        let floor_configuration: FloorConfiguration = parse_floor_configuration(&text).unwrap();
        assert_eq!(
            floor_configuration.ore_factory_name.as_deref(),
            Some("Main")
        );
    }

    #[test]
    fn a_file_without_the_ore_key_shows_no_ore() {
        let floor_configuration: FloorConfiguration =
            parse_floor_configuration(MINIMAL_DOCUMENT).unwrap();
        assert_eq!(floor_configuration.ore_factory_name, None);
    }

    #[test]
    fn an_ore_key_naming_no_factory_is_rejected_showing_how_to_write_it() {
        let config_error: ConfigError =
            parse_floor_configuration(&format!("ore: true\n{MINIMAL_DOCUMENT}")).unwrap_err();
        assert!(config_error.to_string().contains("ore: { factory: Main }"));
    }

    #[test]
    fn the_factories_are_read() {
        assert_eq!(
            parse_floor_configuration(MINIMAL_DOCUMENT)
                .unwrap()
                .factories,
            vec![Factory {
                name: "Main".to_string(),
                zone: Zone {
                    column_number: 1,
                    row_number: 1,
                },
                flows: FactoryFlow::Right,
            }]
        );
    }

    #[test]
    fn a_file_without_factories_is_rejected() {
        let text: String = MINIMAL_DOCUMENT.replace("factories: [{ name: Main, zone: A1 }]\n", "");
        let configuration_fault: ConfigurationFault = parse_floor_configuration(&text).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::NoFactories
        ));
    }

    #[test]
    fn a_line_in_a_factory_the_file_does_not_list_is_rejected() {
        let text: String = MINIMAL_DOCUMENT.replace("    factory: Main", "    factory: Clients");
        let configuration_fault: ConfigurationFault = parse_floor_configuration(&text).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::LineInUnknownFactory { .. }
        ));
    }

    #[test]
    fn a_rocket_line_beside_a_train_line_is_read() {
        let text: String = format!(
            "{}{}",
            minimal_document_shipping_by_train(),
            line_text("support", "ends_at: resolved")
        );
        let floor_configuration: FloorConfiguration = parse_floor_configuration(&text).unwrap();
        let shippings: Vec<Shipping> = floor_configuration
            .lines
            .iter()
            .map(|line: &Line| line.ships_by)
            .collect();
        assert_eq!(shippings, [Shipping::Train, Shipping::Rocket]);
    }

    #[test]
    fn the_lines_keep_the_order_of_the_file() {
        let text: String = document_of_lines(&[
            line_text("zeta", "ends_at: done"),
            line_text("alpha", "ends_at: done"),
        ]);
        let line_keys: Vec<String> = parse_floor_configuration(&text)
            .unwrap()
            .lines
            .into_iter()
            .map(|line: Line| line.key)
            .collect();
        assert_eq!(line_keys, ["zeta", "alpha"]);
    }

    #[test]
    fn a_missing_file_names_its_path() {
        let config_error: ConfigError =
            load_floor_configuration(Path::new("does-not-exist.yaml")).unwrap_err();
        assert!(config_error.to_string().contains("does-not-exist.yaml"));
    }

    fn repository_floor_configuration() -> FloorConfiguration {
        let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../factory.yaml");
        load_floor_configuration(&path).unwrap()
    }

    #[test]
    fn the_repository_factory_yaml_loads_with_its_lines_in_order() {
        let floor_configuration: FloorConfiguration = repository_floor_configuration();
        let line_keys: Vec<&str> = floor_configuration
            .lines
            .iter()
            .map(|line: &Line| line.key.as_str())
            .collect();
        assert_eq!(
            line_keys,
            ["functional", "technical", "bugs", "development"]
        );
    }

    #[test]
    fn the_development_line_of_the_repository_factory_yaml_has_a_storage_for_150_work_items() {
        let floor_configuration: FloorConfiguration = repository_floor_configuration();
        let development_line: &Line = floor_configuration
            .lines
            .iter()
            .find(|line: &&Line| line.key == "development")
            .unwrap();
        let storage: &Storage = development_line.storage.as_ref().unwrap();
        assert_eq!(storage.label.as_str(), "dev::backlog");
        assert_eq!(storage.capacity, Some(150));
    }

    fn minimal_document_with_storage() -> String {
        MINIMAL_DOCUMENT.replace(
            "    ends_at: released",
            "    storage: { name: Backlog, label: \"dev::backlog\" }
    ends_at: released",
        )
    }

    #[test]
    fn the_storage_of_a_line_is_read() {
        let floor_configuration: FloorConfiguration =
            parse_floor_configuration(&minimal_document_with_storage()).unwrap();
        let storage: &Storage = floor_configuration.lines[0].storage.as_ref().unwrap();
        assert_eq!(storage.name, "Backlog");
    }

    #[test]
    fn an_unknown_storage_field_is_rejected() {
        let text: String = minimal_document_with_storage().replace("label:", "size: 3, label:");
        assert!(parse_floor_configuration(&text).is_err());
    }

    #[test]
    fn a_storage_label_used_by_a_step_is_rejected() {
        let text: String = MINIMAL_DOCUMENT.replace(
            "    ends_at: released",
            "    storage: { name: Backlog, label: \"dev::doing\" }
    ends_at: released",
        );
        let configuration_fault: ConfigurationFault = parse_floor_configuration(&text).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::DuplicateLabel { .. }
        ));
    }

    #[test]
    fn a_line_naming_no_parked_tank_has_none() {
        assert!(
            parse_floor_configuration(MINIMAL_DOCUMENT).unwrap().lines[0]
                .parked_tanks
                .is_empty()
        );
    }

    #[test]
    fn the_parked_tanks_of_a_line_keep_the_order_of_the_file() {
        let document_with_parked_tanks: String = MINIMAL_DOCUMENT.replace(
            "    ends_at: released",
            "    parked_tanks:
      - { name: Out of scope, label: \"dev::out-of-scope\" }
      - { name: Waiting for the client, label: \"waiting::client\" }
    ends_at: released",
        );
        assert_eq!(
            parse_floor_configuration(&document_with_parked_tanks)
                .unwrap()
                .lines[0]
                .parked_tanks,
            vec![
                ParkedTank {
                    name: "Out of scope".to_string(),
                    label: Label::from("dev::out-of-scope"),
                },
                ParkedTank {
                    name: "Waiting for the client".to_string(),
                    label: Label::from("waiting::client"),
                },
            ]
        );
    }

    /// The minimal file with a parked tank and features told by a label prefix, as written with the keys of this version.
    fn document_with_every_renamed_key() -> String {
        MINIMAL_DOCUMENT
            .replace(
                "  source: epic",
                "  source: label_prefix\n  label_prefix: \"feature::\"",
            )
            .replace(
                "    ends_at: released",
                "    parked_tanks: [{ name: On hold, label: \"dev::on-hold\" }]
    ends_at: released",
            )
    }

    /// The same file as written with the keys of the version before.
    fn document_with_earlier_keys() -> String {
        document_with_every_renamed_key()
            .replace("  label_prefix:", "  prefix:")
            .replace("parked_tanks:", "parked:")
            .replace("place_count:", "places:")
    }

    #[test]
    fn a_file_with_earlier_keys_gives_the_same_configuration_as_with_the_current_ones() {
        assert_eq!(
            parse_floor_configuration(&document_with_earlier_keys()).unwrap(),
            parse_floor_configuration(&document_with_every_renamed_key()).unwrap()
        );
    }

    #[test]
    fn a_name_written_as_a_bare_number_is_kept_in_a_file_with_earlier_keys() {
        let text: String = document_with_earlier_keys().replace("name: Development", "name: 2024");
        assert_eq!(
            parse_floor_configuration(&text).unwrap().lines[0].name,
            "2024"
        );
    }

    #[test]
    fn an_unknown_key_in_a_file_with_earlier_keys_is_refused_naming_it() {
        let text: String =
            document_with_earlier_keys().replace("expected_days: 1", "expected_days: 1, size: 3");
        let config_error: ConfigError = parse_floor_configuration(&text).unwrap_err();
        assert!(config_error.to_string().contains("`size`"));
    }

    #[test]
    fn a_step_with_both_places_and_a_place_count_is_refused() {
        let text: String = MINIMAL_DOCUMENT.replace("place_count: 1", "places: 1, place_count: 1");
        let config_error: ConfigError = parse_floor_configuration(&text).unwrap_err();
        assert!(config_error.to_string().contains("`places`"));
    }

    #[test]
    fn two_parked_tanks_of_a_line_with_the_same_label_are_rejected() {
        let text: String = MINIMAL_DOCUMENT.replace(
            "    ends_at: released",
            "    parked_tanks:
      - { name: Out of scope, label: \"dev::later\" }
      - { name: Waiting, label: \"dev::later\" }
    ends_at: released",
        );
        let configuration_fault: ConfigurationFault = parse_floor_configuration(&text).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::DuplicateLabel { .. }
        ));
        assert!(
            configuration_fault
                .to_string()
                .contains("parked tank `Waiting` of line `development`")
        );
    }

    #[test]
    fn a_parked_label_used_by_a_step_of_the_line_is_rejected() {
        let text: String = MINIMAL_DOCUMENT.replace(
            "    ends_at: released",
            "    parked_tanks: [{ name: Out of scope, label: \"dev::doing\" }]
    ends_at: released",
        );
        let configuration_fault: ConfigurationFault = parse_floor_configuration(&text).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::DuplicateLabel { .. }
        ));
        assert!(
            configuration_fault
                .to_string()
                .contains("parked tank `Out of scope` of line `development`")
        );
    }

    /// Three support belts sharing a main label and a step: Haropa by e-mail, Haropa otherwise, everything else.
    fn belts_document() -> String {
        let belts_document_without_clients: String = document_of_lines(&[
            line_text(
                "haropa-email",
                "only: { client: haropa, by_email: true }, ends_at: resolved",
            )
            .of_main_label("cat::support")
            .with_step_label("support::doing"),
            line_text(
                "haropa",
                "only: { client: haropa, by_email: false }, ends_at: resolved",
            )
            .of_main_label("cat::support")
            .with_step_label("support::doing"),
            line_text("support", "ends_at: resolved"),
        ]);
        format!(
            r#"clients:
  haropa: {{ name: Haropa, label: "Haropa", projects: ["acme/clients/haropa"] }}
{belts_document_without_clients}"#
        )
    }

    /// The support belts, each with a parked tank of the same label.
    fn belts_document_sharing_a_parked_label() -> String {
        belts_document().replace(
            "steps:",
            r#"parked_tanks: [{ name: Stale, label: "support::stale" }], steps:"#,
        )
    }

    #[test]
    fn lines_told_apart_by_what_they_are_only_for_may_share_a_parked_label() {
        let floor_configuration: FloorConfiguration =
            parse_floor_configuration(&belts_document_sharing_a_parked_label()).unwrap();
        assert!(
            floor_configuration
                .lines
                .iter()
                .all(|line: &Line| !line.parked_tanks.is_empty())
        );
    }

    #[test]
    fn a_line_taking_every_work_item_of_a_main_label_beside_another_that_does_is_rejected() {
        let line_taking_every_work_item: LineText =
            line_text("every-request", "ends_at: resolved").of_main_label("cat::support");
        let text: String = belts_document().replace(
            "lines:\n",
            &format!("lines:\n{line_taking_every_work_item}"),
        );
        let configuration_fault: ConfigurationFault = parse_floor_configuration(&text).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::TwoUnrestrictedLinesOfMainLabel { .. }
        ));
    }

    #[test]
    fn the_clients_are_read() {
        assert_eq!(
            parse_floor_configuration(&belts_document())
                .unwrap()
                .clients,
            vec![Client {
                key: "haropa".to_string(),
                name: "Haropa".to_string(),
                label: Some(Label::from("Haropa")),
                projects: vec!["acme/clients/haropa".to_string()],
            }]
        );
    }

    #[test]
    fn a_configuration_without_a_clients_section_has_no_client() {
        assert!(
            parse_floor_configuration(MINIMAL_DOCUMENT)
                .unwrap()
                .clients
                .is_empty()
        );
    }

    #[test]
    fn what_a_line_is_only_for_is_read() {
        let lines: Vec<Line> = parse_floor_configuration(&belts_document()).unwrap().lines;
        let line_onlys: Vec<Option<LineOnly>> =
            lines.into_iter().map(|line: Line| line.only).collect();
        let haropa_client_key: Option<String> = Some("haropa".to_string());
        assert_eq!(
            line_onlys,
            vec![
                Some(LineOnly {
                    client: haropa_client_key.clone(),
                    by_email: Some(true),
                }),
                Some(LineOnly {
                    client: haropa_client_key,
                    by_email: Some(false),
                }),
                None,
            ]
        );
    }

    #[test]
    fn lines_of_different_main_labels_may_share_a_step_label() {
        let text: String = document_of_lines(&[
            line_text("dev", "ends_at: released").with_step_label("dev::go-prod"),
            line_text("support", "ends_at: resolved").with_step_label("dev::go-prod"),
        ]);
        assert!(parse_floor_configuration(&text).is_ok());
    }

    #[test]
    fn a_line_only_for_a_client_that_is_not_listed_is_rejected() {
        let text: String = belts_document().replace(
            "only: { client: haropa, by_email: false }",
            "only: { client: rouen }",
        );
        let configuration_fault: ConfigurationFault = parse_floor_configuration(&text).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::UnknownClient { .. }
        ));
        assert!(
            configuration_fault.to_string().contains("`haropa`")
                && configuration_fault.to_string().contains("`rouen`")
        );
    }

    #[test]
    fn a_client_with_neither_a_label_nor_a_project_is_rejected() {
        let text: String = belts_document().replace(
            r#"{ name: Haropa, label: "Haropa", projects: ["acme/clients/haropa"] }"#,
            "{ name: Haropa }",
        );
        let configuration_fault: ConfigurationFault = parse_floor_configuration(&text).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::ClientWithoutLabelOrProject { .. }
        ));
    }

    #[test]
    fn two_lines_of_a_main_label_whose_restrictions_overlap_are_rejected() {
        let text: String = belts_document().replace("by_email: false", "by_email: true");
        let configuration_fault: ConfigurationFault = parse_floor_configuration(&text).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::OverlappingRestrictionsOfMainLabel { .. }
        ));
    }

    fn minimal_document_shipping_by_train() -> String {
        MINIMAL_DOCUMENT
            .replace("zone: A1", "zone: A1, flows: down")
            .replace(
                "    ends_at: released",
                "    ends_at: released\n    ships_by: train",
            )
    }

    #[test]
    fn a_line_naming_the_train_ships_by_train() {
        let floor_configuration: FloorConfiguration =
            parse_floor_configuration(&minimal_document_shipping_by_train()).unwrap();
        assert_eq!(floor_configuration.lines[0].ships_by, Shipping::Train);
    }

    #[test]
    fn a_line_naming_no_way_of_shipping_ships_by_rocket() {
        let floor_configuration: FloorConfiguration =
            parse_floor_configuration(MINIMAL_DOCUMENT).unwrap();
        assert_eq!(floor_configuration.lines[0].ships_by, Shipping::Rocket);
    }

    #[test]
    fn an_unknown_way_of_shipping_is_rejected() {
        let text: String = MINIMAL_DOCUMENT.replace(
            "    ends_at: released",
            "    ends_at: released\n    ships_by: boat",
        );
        let configuration_fault: ConfigurationFault = parse_floor_configuration(&text).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::UnknownShipping { .. }
        ));
        assert!(
            configuration_fault.to_string().contains("`development`")
                && configuration_fault.to_string().contains("`boat`")
        );
    }

    #[test]
    fn the_group_of_a_line_shipping_by_train_is_read() {
        let document_with_a_group: String = format!(
            "{}    group: From us\n",
            minimal_document_shipping_by_train()
        );
        assert_eq!(
            parse_floor_configuration(&document_with_a_group)
                .unwrap()
                .lines[0]
                .group
                .as_deref(),
            Some("From us")
        );
    }

    #[test]
    fn a_line_naming_no_group_has_none() {
        assert_eq!(
            parse_floor_configuration(MINIMAL_DOCUMENT).unwrap().lines[0].group,
            None
        );
    }

    #[test]
    fn a_line_shipping_by_train_that_another_line_feeds_is_rejected() {
        let text: String = document_of_lines(&[
            line_text("spec", "feeds: support"),
            line_text("support", "ends_at: resolved, ships_by: train"),
        ])
        .replace("zone: A1", "zone: A1, flows: down");
        let configuration_fault: ConfigurationFault =
            parse_floor_configuration(&text).first_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::ColumnIsFed { .. }
        ));
        assert!(
            configuration_fault.to_string().contains("`support`")
                && configuration_fault.to_string().contains("`spec`")
        );
    }

    #[test]
    fn a_line_shipping_by_train_keeps_its_exits() {
        let text: String = minimal_document_shipping_by_train().replace(
            "    ends_at: released",
            "    exits: [{ name: Dropped, label: \"dev::dropped\" }]\n    ends_at: released",
        );
        let floor_configuration: FloorConfiguration = parse_floor_configuration(&text).unwrap();
        assert_eq!(floor_configuration.lines[0].exits[0].name, "Dropped");
    }

    #[test]
    fn a_line_saying_which_way_it_flows_is_refused_at_its_flows() {
        let text: String = format!("{}    flows: up\n", minimal_document_shipping_by_train());
        let placed_fault: PlacedFault = parse_floor_configuration(&text).only_placed_fault();
        assert!(matches!(
            placed_fault.configuration_fault,
            ConfigurationFault::FlowsOnLine { .. }
        ));
        assert_eq!(
            placed_fault.configuration_place.to_string(),
            "lines.development.flows"
        );
    }

    #[test]
    fn the_error_about_several_faults_tells_every_message() {
        let text: String = MINIMAL_DOCUMENT
            .replace("place_count: 1", "place_count: 0")
            .replace("source: epic", "source: tarot");
        let fault_message: String = parse_floor_configuration(&text).unwrap_err().to_string();
        assert!(fault_message.starts_with("the configuration has 2 faults:"));
        assert!(fault_message.contains("`tarot`") && fault_message.contains("place_count = 0"));
    }
}
