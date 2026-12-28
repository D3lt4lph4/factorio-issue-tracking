//! Whether the code gives the answers of the TLA+ model: each file of `model/tla/runs/answers/` holds what the rules of
//! `model/tla/computed/LineOfWorkItem.tla`, those `BackEnd.tla` uses, answer for every case of a small size, and the
//! code is asked the same questions.
//! It must not contain an answer of its own: a difference is a fault of the code or of the model, to be judged by a person.

mod answered_floor_configuration;
mod asked_floor_configuration;
mod asked_work_item;
mod configuration_verdict;
mod disagreement;
mod model_answers_file;
mod work_item_answer;

use crate::aggregates::synced_work_item::work_item::WorkItem;
use crate::computed::checks_of_configuration::validate_floor_configuration::validate_floor_configuration;
use crate::computed::checks_of_configuration::validated::Validated;
use crate::computed::floor_plan::FloorConfiguration;
use crate::label::Label;

use crate::computed::line_of_work_item::chosen_main_label::chosen_main_label;
use crate::computed::line_of_work_item::line_holding_work_item::{
    HoldingLine, line_holding_work_item,
};
use answered_floor_configuration::{AnsweredFloorConfiguration, WorkItemAnswers};
use asked_work_item::AskedWorkItem;
use configuration_verdict::ConfigurationVerdict;
use disagreement::{Disagreement, assert_no_disagreement};
use model_answers_file::every_model_answers_file;
use work_item_answer::{WorkItemAnswer, readable_answer};

#[test]
fn the_checks_accept_and_refuse_the_configurations_that_the_model_does() {
    let mut configuration_count: usize = 0;
    let mut disagreements: Vec<Disagreement> = vec![];
    for model_answers_file in every_model_answers_file() {
        let client_keys: Vec<&str> = model_answers_file.client_keys();
        for answered_floor_configuration in &model_answers_file.answered_floor_configurations {
            configuration_count += 1;
            let code_verdict: ConfigurationVerdict =
                ConfigurationVerdict::of_code(&validate_floor_configuration(
                    &answered_floor_configuration
                        .asked_floor_configuration
                        .written(&client_keys),
                ));
            if code_verdict != answered_floor_configuration.verdict {
                disagreements.push(Disagreement {
                    question: "does the configuration pass the checks?",
                    asked_about: answered_floor_configuration
                        .asked_floor_configuration
                        .to_string(),
                    model_answer: answered_floor_configuration.verdict.to_string(),
                    code_answer: code_verdict.to_string(),
                });
            }
        }
    }
    assert_no_disagreement("configurations", configuration_count, &disagreements);
}

#[test]
fn the_main_label_chosen_is_the_one_the_model_chooses() {
    assert_answers_of_model(
        "which main label decides the line?",
        |work_item_answers: &WorkItemAnswers| &work_item_answers.chosen_main_labels,
        |floor_configuration: &FloorConfiguration, work_item: &WorkItem| {
            chosen_main_label(floor_configuration, work_item)
                .map(|main_label: &Label| main_label.to_string())
        },
    );
}

#[test]
fn the_line_holding_a_work_item_is_the_one_the_model_gives() {
    assert_answers_of_model(
        "which line holds the work item?",
        |work_item_answers: &WorkItemAnswers| &work_item_answers.keys_of_holding_lines,
        |floor_configuration: &FloorConfiguration, work_item: &WorkItem| {
            line_holding_work_item(floor_configuration, work_item)
                .map(|holding_line: HoldingLine| holding_line.line.key.clone())
        },
    );
}

/// Asks one question about every work item on every configuration the model accepts. `answers_of_model` picks the answers
/// to it, one per work item.
fn assert_answers_of_model(
    question: &'static str,
    answers_of_model: impl Fn(&WorkItemAnswers) -> &Vec<WorkItemAnswer>,
    answer_of_code: impl Fn(&FloorConfiguration, &WorkItem) -> WorkItemAnswer,
) {
    let mut case_count: usize = 0;
    let mut disagreements: Vec<Disagreement> = vec![];
    for model_answers_file in every_model_answers_file() {
        let client_keys: Vec<&str> = model_answers_file.client_keys();
        let asked_work_items: &[AskedWorkItem] = &model_answers_file.asked_work_items;
        let work_items: Vec<WorkItem> = asked_work_items
            .iter()
            .map(AskedWorkItem::work_item)
            .collect();
        for answered_floor_configuration in &model_answers_file.answered_floor_configurations {
            let Some(work_item_answers): &Option<WorkItemAnswers> =
                &answered_floor_configuration.work_item_answers
            else {
                continue;
            };
            let floor_configuration: FloorConfiguration =
                accepted_floor_configuration(answered_floor_configuration, &client_keys);
            let model_answers: &Vec<WorkItemAnswer> = answers_of_model(work_item_answers);
            for (work_item_index, work_item) in work_items.iter().enumerate() {
                case_count += 1;
                let model_answer: &WorkItemAnswer = &model_answers[work_item_index];
                let code_answer: WorkItemAnswer = answer_of_code(&floor_configuration, work_item);
                if &code_answer != model_answer {
                    disagreements.push(Disagreement {
                        question,
                        asked_about: format!(
                            "{}\n{}",
                            answered_floor_configuration.asked_floor_configuration,
                            asked_work_items[work_item_index]
                        ),
                        model_answer: readable_answer(model_answer),
                        code_answer: readable_answer(&code_answer),
                    });
                }
            }
        }
    }
    assert_no_disagreement("work items on a configuration", case_count, &disagreements);
}

/// The configuration as the code keeps it, once the model has accepted it.
fn accepted_floor_configuration(
    answered_floor_configuration: &AnsweredFloorConfiguration,
    client_keys: &[&str],
) -> FloorConfiguration {
    let validated_floor_configuration: Validated<FloorConfiguration> = validate_floor_configuration(
        &answered_floor_configuration
            .asked_floor_configuration
            .written(client_keys),
    );
    let Ok(floor_configuration): Validated<FloorConfiguration> = validated_floor_configuration
    else {
        panic!(
            "the code refuses a configuration that the model accepts, so no work item can be asked about\n{}",
            answered_floor_configuration.asked_floor_configuration
        );
    };
    floor_configuration
}
