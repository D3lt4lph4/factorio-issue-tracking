//! A floor configuration in words, for the message of a failed test.

use factory_domain::aggregates::floor_configuration::check::Check;
use factory_domain::aggregates::floor_configuration::client::Client;
use factory_domain::aggregates::floor_configuration::line_only::LineOnly;
use factory_domain::computed::floor_plan::FloorPlan;
use factory_domain::computed::floor_plan::exit_plan::ExitPlan;
use factory_domain::computed::floor_plan::factory_plan::FactoryPlan;
use factory_domain::computed::floor_plan::line_plan::LinePlan;
use factory_domain::computed::floor_plan::parked_tank_plan::ParkedTankPlan;
use factory_domain::computed::floor_plan::step_plan::StepPlan;
use factory_domain::computed::floor_plan::storage_plan::StoragePlan;
use factory_domain::label::Label;

/// The factories, the lines in order, the priority, the clients and the checks. Labels and names are quoted, so that a
/// blank one is seen.
pub fn readable_floor_configuration(floor_configuration: &FloorPlan) -> String {
    let readable_factories: Vec<String> = floor_configuration
        .factories
        .iter()
        .map(|factory: &FactoryPlan| format!("{:?} in zone {}", factory.name, factory.zone))
        .collect();
    let readable_lines: Vec<String> = floor_configuration
        .lines
        .iter()
        .map(readable_line)
        .collect();
    let client_keys: Vec<&str> = floor_configuration
        .clients
        .iter()
        .map(|client: &Client| client.key.as_str())
        .collect();
    let readable_checks: Vec<String> = floor_configuration
        .checks
        .iter()
        .map(|check: &Check| format!("applies to {:?}", check.applies_to))
        .collect();
    format!(
        "floor configuration:\n  factories: [{}]\n{}\n  main label priority: {:?}\n  clients: {client_keys:?}\n  checks: [{}]",
        readable_factories.join(", "),
        readable_lines.join("\n"),
        floor_configuration.main_label_priority,
        readable_checks.join(", ")
    )
}

fn readable_line(line: &LinePlan) -> String {
    let step_labels: Vec<&Label> = line
        .steps
        .iter()
        .map(|step: &StepPlan| &step.label)
        .collect();
    let exit_labels: Vec<&Label> = line
        .exits
        .iter()
        .map(|exit: &ExitPlan| &exit.label)
        .collect();
    let storage_label: Option<&Label> = line
        .storage
        .as_ref()
        .map(|storage: &StoragePlan| &storage.label);
    let parked_tank_labels: Vec<&Label> = line
        .parked_tanks
        .iter()
        .map(|parked_tank: &ParkedTankPlan| &parked_tank.label)
        .collect();
    format!(
        "  {}: in factory {:?}, main label {:?}, {}, steps {step_labels:?}, exits {exit_labels:?}, storage {storage_label:?}, parked tanks {parked_tank_labels:?}",
        line.key,
        line.factory_name,
        line.main_label,
        readable_restriction(line.only.as_ref())
    )
}

fn readable_restriction(line_only: Option<&LineOnly>) -> String {
    let Some(line_only): Option<&LineOnly> = line_only else {
        return "not restricted".to_string();
    };
    let client_words: String = match &line_only.client {
        Some(client_key) => format!("of client {client_key}"),
        None => "of any client or none".to_string(),
    };
    let origin_words: &str = match line_only.by_email {
        Some(true) => "created by e-mail",
        Some(false) => "not created by e-mail",
        None => "however created",
    };
    format!("only work items {client_words}, {origin_words}")
}
