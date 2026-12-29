use indexmap::IndexMap;

use factory_domain::aggregates::floor_configuration::FloorConfiguration;
use factory_domain::aggregates::floor_configuration::check::Check;
use factory_domain::aggregates::floor_configuration::check_scope::{ALL_LINES, CheckScope};
use factory_domain::aggregates::floor_configuration::client::Client;
use factory_domain::aggregates::floor_configuration::exit::Exit;
use factory_domain::aggregates::floor_configuration::factory::Factory;
use factory_domain::aggregates::floor_configuration::factory_flow::FactoryFlow;
use factory_domain::aggregates::floor_configuration::feature_source::FeatureSource;
use factory_domain::aggregates::floor_configuration::gitlab_scope::GitlabScope;
use factory_domain::aggregates::floor_configuration::line::Line;
use factory_domain::aggregates::floor_configuration::line_only::LineOnly;
use factory_domain::aggregates::floor_configuration::parked_tank::ParkedTank;
use factory_domain::aggregates::floor_configuration::shipping::Shipping;
use factory_domain::aggregates::floor_configuration::step::Step;
use factory_domain::aggregates::floor_configuration::step_requirement::StepRequirement;
use factory_domain::aggregates::floor_configuration::storage::Storage;
use factory_domain::label::Label;

use crate::written_as_word::WrittenAsWord;
use crate::written_floor_configuration::{
    WrittenCheck, WrittenClient, WrittenExit, WrittenFactory, WrittenFeatureSource,
    WrittenFloorConfiguration, WrittenGitlabScope, WrittenLine, WrittenLineOnly, WrittenOre,
    WrittenParkedTank, WrittenStep, WrittenStorage,
};

/// The configuration as a document writes it: what the owner left out stays out.
pub fn written_of_floor_configuration(
    floor_configuration: FloorConfiguration,
) -> WrittenFloorConfiguration {
    // Taken apart whole, here and below, so that the compiler finds a part added later and forgotten here.
    let FloorConfiguration {
        gitlab,
        feature_source,
        factories,
        lines,
        main_label_priority,
        checks,
        clients,
        ore_factory_name,
    }: FloorConfiguration = floor_configuration;
    WrittenFloorConfiguration {
        gitlab: written_gitlab_scope_of(gitlab),
        features: written_feature_source_of(feature_source),
        written_factories: factories.into_iter().map(written_factory_of).collect(),
        lines: lines.into_iter().map(written_line_of).collect(),
        main_label_priority: main_label_priority.into_iter().map(label_name).collect(),
        checks: checks.into_iter().map(written_check_of).collect(),
        written_ore: ore_factory_name.map(|factory_name: String| WrittenOre { factory_name }),
        clients: written_clients_of(clients),
    }
}

fn label_name(label: Label) -> String {
    label.as_str().to_string()
}

fn written_gitlab_scope_of(gitlab_scope: GitlabScope) -> WrittenGitlabScope {
    let GitlabScope { groups, projects }: GitlabScope = gitlab_scope;
    WrittenGitlabScope { groups, projects }
}

fn written_feature_source_of(feature_source: FeatureSource) -> WrittenFeatureSource {
    let FeatureSource { kind, label_prefix }: FeatureSource = feature_source;
    WrittenFeatureSource {
        source: kind.word().to_string(),
        label_prefix,
    }
}

fn written_factory_of(factory: Factory) -> WrittenFactory {
    let Factory { name, zone, flows }: Factory = factory;
    WrittenFactory {
        name,
        zone,
        flows: flows.map(|factory_flow: FactoryFlow| factory_flow.word().to_string()),
    }
}

/// The line under its key.
fn written_line_of(line: Line) -> (String, WrittenLine) {
    let Line {
        key,
        name,
        factory_name,
        main_label,
        only,
        steps,
        exits,
        storage,
        parked_tanks,
        feeds,
        ends_at,
        ships_by,
        group,
    }: Line = line;
    let written_line: WrittenLine = WrittenLine {
        name,
        factory_name,
        main_label: main_label.map(label_name),
        only: only.map(written_line_only_of),
        ships_by: ships_by.map(|shipping: Shipping| shipping.word().to_string()),
        group,
        steps: steps.into_iter().map(written_step_of).collect(),
        exits: exits.into_iter().map(written_exit_of).collect(),
        storage: storage.map(written_storage_of),
        parked_tanks: parked_tanks
            .into_iter()
            .map(written_parked_tank_of)
            .collect(),
        feeds,
        ends_at,
    };
    (key, written_line)
}

fn written_line_only_of(line_only: LineOnly) -> WrittenLineOnly {
    let LineOnly { client, by_email }: LineOnly = line_only;
    WrittenLineOnly { client, by_email }
}

fn written_step_of(step: Step) -> WrittenStep {
    let Step {
        name,
        label,
        place_count,
        expected_days,
        requires,
    }: Step = step;
    WrittenStep {
        name,
        label: label_name(label),
        place_count,
        expected_days,
        requires: requires
            .into_iter()
            .map(|step_requirement: StepRequirement| step_requirement.word().to_string())
            .collect(),
    }
}

fn written_exit_of(exit: Exit) -> WrittenExit {
    let Exit { name, label }: Exit = exit;
    WrittenExit {
        name,
        label: label_name(label),
    }
}

fn written_storage_of(storage: Storage) -> WrittenStorage {
    let Storage {
        name,
        label,
        capacity,
        priority_prefix,
    }: Storage = storage;
    WrittenStorage {
        name,
        label: label_name(label),
        capacity,
        priority_prefix,
    }
}

fn written_parked_tank_of(parked_tank: ParkedTank) -> WrittenParkedTank {
    let ParkedTank { name, label }: ParkedTank = parked_tank;
    WrittenParkedTank {
        name,
        label: label_name(label),
    }
}

fn written_check_of(check: Check) -> WrittenCheck {
    let Check {
        name,
        applies_to,
        pattern,
    }: Check = check;
    WrittenCheck {
        name,
        applies_to: match applies_to {
            CheckScope::EveryLine => ALL_LINES.to_string(),
            CheckScope::OneLine { line_key } => line_key,
        },
        pattern,
    }
}

fn written_clients_of(clients: Vec<Client>) -> IndexMap<String, WrittenClient> {
    clients
        .into_iter()
        .map(|client: Client| {
            let Client {
                key,
                name,
                label,
                projects,
            }: Client = client;
            let written_client: WrittenClient = WrittenClient {
                name,
                label: label.map(label_name),
                projects,
            };
            (key, written_client)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use factory_domain::aggregates::floor_configuration::FloorConfiguration;

    use crate::json_document::{document_of, floor_configuration_in_document};

    fn read_then_written(document: &str) -> String {
        let floor_configuration: FloorConfiguration =
            floor_configuration_in_document(document).unwrap();
        document_of(&floor_configuration)
    }

    /// Among them a blank label, a direction and a vehicle that are the usual ones, a prefix without effect: each is
    /// written back as it was, and not as what it comes to.
    #[test]
    fn a_document_writing_every_key_is_written_back_the_same() {
        let document: &str = concat!(
            r#"{"gitlab":{"groups":["acme"],"projects":["other/website"]},"#,
            r#""features":{"source":"epic","label_prefix":"feature::"},"#,
            r#""factories":[{"name":" Main ","zone":"b2","flows":"right"}],"#,
            r#""lines":{"zeta":{"name":"Zeta","factory":" Main ","main_label":" ","only":{"client":"haropa","by_email":false},"#,
            r#""ships_by":"rocket","group":"From us","#,
            r#""steps":[{"name":"Doing","label":"dev::doing","place_count":0,"expected_days":1.5,"requires":["reviewer","merge_request","reviewer"]}],"#,
            r#""exits":[{"name":"Dropped","label":"dev::dropped"}],"#,
            r#""storage":{"name":"Backlog","label":"dev::backlog","capacity":3,"priority_prefix":"priority::"},"#,
            r#""parked_tanks":[{"name":"On hold","label":"dev::on-hold"}],"feeds":"alpha","ends_at":"released"},"#,
            r#""alpha":{"name":"Alpha","only":{},"steps":[],"exits":[],"parked_tanks":[]}},"#,
            r#""main_label_priority":["cat::dev",""],"#,
            r#""checks":[{"name":"Task","applies_to":"all","pattern":"("}],"#,
            r#""ore":{"factory":" Main "},"#,
            r#""clients":{"rouen":{"name":"Rouen","projects":[]},"haropa":{"name":"Haropa","label":"","projects":["/acme"]}}}"#,
        );
        assert_eq!(read_then_written(document), document);
    }

    #[test]
    fn a_document_leaving_out_every_optional_key_is_written_back_without_them() {
        let document: &str = concat!(
            r#"{"gitlab":{"groups":[],"projects":[]},"features":{"source":"parent"},"factories":[{"name":"Main","zone":"A1"}],"#,
            r#""lines":{"dev":{"name":"Dev","steps":[{"name":"Doing","label":"dev::doing","place_count":1,"expected_days":1.0,"requires":[]}],"#,
            r#""exits":[],"storage":{"name":"Backlog","label":"dev::backlog"},"parked_tanks":[]}},"#,
            r#""main_label_priority":[],"checks":[],"clients":{}}"#,
        );
        assert_eq!(read_then_written(document), document);
    }
}
