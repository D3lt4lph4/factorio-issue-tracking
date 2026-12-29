use indexmap::IndexMap;

use factory_domain::aggregates::floor_configuration::FloorConfiguration;
use factory_domain::aggregates::floor_configuration::check::Check;
use factory_domain::aggregates::floor_configuration::check_scope::{ALL_LINES, CheckScope};
use factory_domain::aggregates::floor_configuration::client::Client;
use factory_domain::aggregates::floor_configuration::exit::Exit;
use factory_domain::aggregates::floor_configuration::factory::Factory;
use factory_domain::aggregates::floor_configuration::factory_flow::FactoryFlow;
use factory_domain::aggregates::floor_configuration::feature_source::FeatureSource;
use factory_domain::aggregates::floor_configuration::feature_source_kind::FeatureSourceKind;
use factory_domain::aggregates::floor_configuration::gitlab_scope::GitlabScope;
use factory_domain::aggregates::floor_configuration::line::Line;
use factory_domain::aggregates::floor_configuration::line_only::LineOnly;
use factory_domain::aggregates::floor_configuration::parked_tank::ParkedTank;
use factory_domain::aggregates::floor_configuration::shipping::Shipping;
use factory_domain::aggregates::floor_configuration::step::Step;
use factory_domain::aggregates::floor_configuration::step_requirement::StepRequirement;
use factory_domain::aggregates::floor_configuration::storage::Storage;
use factory_domain::computed::checks_of_configuration::configuration_fault::ConfigurationFault;
use factory_domain::computed::checks_of_configuration::configuration_place::ConfigurationPlace;
use factory_domain::computed::checks_of_configuration::validated::{
    Validated, all_sound, faults_of, sound_unless,
};
use factory_domain::label::Label;

use crate::written_as_word::WrittenAsWord;
use crate::written_floor_configuration::{
    WrittenCheck, WrittenClient, WrittenExit, WrittenFactory, WrittenFeatureSource,
    WrittenFloorConfiguration, WrittenGitlabScope, WrittenLine, WrittenLineOnly, WrittenOre,
    WrittenParkedTank, WrittenStep, WrittenStorage,
};

/// The configuration that the document writes, or every word that is not on its closed list. Nothing else is looked at: a
/// configuration may have faults.
pub fn floor_configuration_of_written(
    written_floor_configuration: WrittenFloorConfiguration,
) -> Validated<FloorConfiguration> {
    // Taken apart whole, here and below, so that the compiler finds a key added later and forgotten here.
    let WrittenFloorConfiguration {
        gitlab,
        features,
        written_factories,
        lines,
        main_label_priority,
        checks,
        written_ore,
        clients,
    }: WrittenFloorConfiguration = written_floor_configuration;
    let feature_source: Validated<FeatureSource> = feature_source_of(features);
    let factories: Validated<Vec<Factory>> =
        all_sound(written_factories.into_iter().enumerate().map(
            |(factory_index, written_factory): (usize, WrittenFactory)| {
                factory_of(factory_index, written_factory)
            },
        ));
    let lines: Validated<Vec<Line>> = all_sound(
        lines
            .into_iter()
            .map(|(line_key, written_line): (String, WrittenLine)| line_of(line_key, written_line)),
    );
    sound_unless(
        [
            faults_of(&feature_source),
            faults_of(&factories),
            faults_of(&lines),
        ]
        .concat(),
    )?;
    Ok(FloorConfiguration {
        gitlab: gitlab_scope_of(gitlab),
        feature_source: feature_source?,
        factories: factories?,
        lines: lines?,
        main_label_priority: main_label_priority.into_iter().map(Label::from).collect(),
        checks: checks.into_iter().map(check_of).collect(),
        clients: clients_of(clients),
        ore_factory_name: written_ore.map(|WrittenOre { factory_name }: WrittenOre| factory_name),
    })
}

fn gitlab_scope_of(written_gitlab_scope: WrittenGitlabScope) -> GitlabScope {
    let WrittenGitlabScope { groups, projects }: WrittenGitlabScope = written_gitlab_scope;
    GitlabScope { groups, projects }
}

fn feature_source_of(written_feature_source: WrittenFeatureSource) -> Validated<FeatureSource> {
    let WrittenFeatureSource {
        source,
        label_prefix,
    }: WrittenFeatureSource = written_feature_source;
    let Some(kind): Option<FeatureSourceKind> = FeatureSourceKind::of_word(&source) else {
        return Err(vec![
            ConfigurationFault::UnknownFeatureSource {
                feature_source: source,
            }
            .at(ConfigurationPlace::section("features").key("source")),
        ]);
    };
    Ok(FeatureSource { kind, label_prefix })
}

fn factory_of(factory_index: usize, written_factory: WrittenFactory) -> Validated<Factory> {
    let WrittenFactory { name, zone, flows }: WrittenFactory = written_factory;
    let flows: Option<FactoryFlow> = match flows {
        None => None,
        Some(flow_word) => Some(FactoryFlow::of_word(&flow_word).ok_or_else(|| {
            let factory_place: ConfigurationPlace =
                ConfigurationPlace::section("factories").list_position(factory_index);
            vec![
                ConfigurationFault::UnknownFlow {
                    factory_name: name.trim().to_string(),
                    flow: flow_word,
                }
                .at(factory_place.key("flows")),
            ]
        })?),
    };
    Ok(Factory { name, zone, flows })
}

fn line_of(line_key: String, written_line: WrittenLine) -> Validated<Line> {
    let WrittenLine {
        name,
        factory_name,
        main_label,
        only,
        ships_by,
        group,
        steps,
        exits,
        storage,
        parked_tanks,
        feeds,
        ends_at,
    }: WrittenLine = written_line;
    let steps: Validated<Vec<Step>> = all_sound(steps.into_iter().enumerate().map(
        |(step_index, written_step): (usize, WrittenStep)| {
            step_of(&line_key, step_index, written_step)
        },
    ));
    let ships_by: Validated<Option<Shipping>> = shipping_of(&line_key, ships_by);
    sound_unless([faults_of(&steps), faults_of(&ships_by)].concat())?;
    Ok(Line {
        key: line_key,
        name,
        factory_name,
        main_label: main_label.map(Label::from),
        only: only.map(line_only_of),
        steps: steps?,
        exits: exits.into_iter().map(exit_of).collect(),
        storage: storage.map(storage_of),
        parked_tanks: parked_tanks.into_iter().map(parked_tank_of).collect(),
        feeds,
        ends_at,
        ships_by: ships_by?,
        group,
    })
}

fn shipping_of(line_key: &str, shipping_word: Option<String>) -> Validated<Option<Shipping>> {
    let Some(shipping_word): Option<String> = shipping_word else {
        return Ok(None);
    };
    let Some(shipping): Option<Shipping> = Shipping::of_word(&shipping_word) else {
        return Err(vec![
            ConfigurationFault::UnknownShipping {
                line_key: line_key.to_string(),
                shipping: shipping_word,
            }
            .at(ConfigurationPlace::line(line_key).key("ships_by")),
        ]);
    };
    Ok(Some(shipping))
}

fn line_only_of(written_line_only: WrittenLineOnly) -> LineOnly {
    let WrittenLineOnly { client, by_email }: WrittenLineOnly = written_line_only;
    LineOnly { client, by_email }
}

fn step_of(line_key: &str, step_index: usize, written_step: WrittenStep) -> Validated<Step> {
    let WrittenStep {
        name,
        label,
        place_count,
        expected_days,
        requires,
    }: WrittenStep = written_step;
    let requires_place: ConfigurationPlace = ConfigurationPlace::line(line_key)
        .key("steps")
        .list_position(step_index)
        .key("requires");
    // Each unknown requirement is refused at its own place in the list.
    let requires: Vec<StepRequirement> = all_sound(requires.into_iter().enumerate().map(
        |(requirement_index, requirement_word): (usize, String)| {
            StepRequirement::of_word(&requirement_word).ok_or_else(|| {
                vec![
                    ConfigurationFault::UnknownRequirement {
                        line_key: line_key.to_string(),
                        step_name: name.clone(),
                        requirement: requirement_word,
                    }
                    .at(requires_place.clone().list_position(requirement_index)),
                ]
            })
        },
    ))?;
    Ok(Step {
        name,
        label: Label::from(label),
        place_count,
        expected_days,
        requires,
    })
}

fn exit_of(written_exit: WrittenExit) -> Exit {
    let WrittenExit { name, label }: WrittenExit = written_exit;
    Exit {
        name,
        label: Label::from(label),
    }
}

fn storage_of(written_storage: WrittenStorage) -> Storage {
    let WrittenStorage {
        name,
        label,
        capacity,
        priority_prefix,
    }: WrittenStorage = written_storage;
    Storage {
        name,
        label: Label::from(label),
        capacity,
        priority_prefix,
    }
}

fn parked_tank_of(written_parked_tank: WrittenParkedTank) -> ParkedTank {
    let WrittenParkedTank { name, label }: WrittenParkedTank = written_parked_tank;
    ParkedTank {
        name,
        label: Label::from(label),
    }
}

fn check_of(written_check: WrittenCheck) -> Check {
    let WrittenCheck {
        name,
        applies_to,
        pattern,
    }: WrittenCheck = written_check;
    Check {
        name,
        applies_to: check_scope_of(applies_to),
        pattern,
    }
}

/// `all` is every line, any other text the key of one: the checks say whether there is such a line.
fn check_scope_of(written_check_scope: String) -> CheckScope {
    if written_check_scope == ALL_LINES {
        CheckScope::EveryLine
    } else {
        CheckScope::OneLine {
            line_key: written_check_scope,
        }
    }
}

fn clients_of(written_clients: IndexMap<String, WrittenClient>) -> Vec<Client> {
    written_clients
        .into_iter()
        .map(|(client_key, written_client): (String, WrittenClient)| {
            let WrittenClient {
                name,
                label,
                projects,
            }: WrittenClient = written_client;
            Client {
                key: client_key,
                name,
                label: label.map(Label::from),
                projects,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json_document::floor_configuration_in_document;
    use factory_domain::computed::checks_of_configuration::placed_fault::PlacedFault;

    const SOUND_DOCUMENT: &str = r#"{
        "features": { "source": "epic" },
        "factories": [{ "name": "Main", "zone": "A1", "flows": "right" }],
        "lines": { "development": {
            "name": "Development", "factory": "Main", "main_label": "cat::dev", "ends_at": "released", "ships_by": "rocket",
            "steps": [{ "name": "Doing", "label": "dev::doing", "place_count": 1, "expected_days": 1, "requires": ["reviewer"] }]
        } }
    }"#;

    /// The faults of `SOUND_DOCUMENT` once each text is replaced by the one beside it.
    fn faults_with(replacements: &[(&str, &str)]) -> Vec<PlacedFault> {
        let mut document: String = SOUND_DOCUMENT.to_string();
        for (sound_text, faulty_text) in replacements {
            assert!(document.contains(sound_text), "{sound_text}");
            document = document.replacen(sound_text, faulty_text, 1);
        }
        faults_of(&floor_configuration_in_document(&document))
    }

    fn only_fault_with(sound_text: &str, faulty_text: &str) -> PlacedFault {
        let placed_faults: Vec<PlacedFault> = faults_with(&[(sound_text, faulty_text)]);
        let [placed_fault]: &[PlacedFault] = placed_faults.as_slice() else {
            panic!("one fault is expected, not {placed_faults:?}");
        };
        placed_fault.clone()
    }

    #[test]
    fn an_unknown_direction_is_refused_at_the_direction() {
        assert_eq!(
            only_fault_with("\"right\"", "\"sideways\"").to_string(),
            "factories[0].flows: factory `Main` flows `sideways`, which is unknown; allowed values are right, down, up"
        );
    }

    #[test]
    fn an_unknown_feature_source_is_rejected_naming_it() {
        assert_eq!(
            only_fault_with("\"epic\"", "\"project\"").to_string(),
            "features.source: features source `project` is unknown; allowed values are epic, label_prefix, parent"
        );
    }

    #[test]
    fn a_step_with_an_unknown_requirement_is_rejected() {
        assert_eq!(
            only_fault_with("[\"reviewer\"]", "[\"reviewer\", \"coffee\"]").to_string(),
            "lines.development.steps[0].requires[1]: step `Doing` of line `development` requires `coffee`; allowed values are merge_request, reviewer"
        );
    }

    #[test]
    fn the_unknown_words_of_a_document_are_refused_together() {
        let places: Vec<String> = faults_with(&[
            ("\"epic\"", "\"tarot\""),
            ("\"right\"", "\"left\""),
            ("[\"reviewer\"]", "[\"coffee\"]"),
            ("\"rocket\"", "\"boat\""),
        ])
        .iter()
        .map(|placed_fault: &PlacedFault| placed_fault.configuration_place.to_string())
        .collect();
        assert_eq!(
            places,
            [
                "features.source",
                "factories[0].flows",
                "lines.development.steps[0].requires[0]",
                "lines.development.ships_by",
            ]
        );
    }
}
