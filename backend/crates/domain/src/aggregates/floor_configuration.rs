pub mod check;
pub mod check_scope;
pub mod client;
pub mod exit;
pub mod factory;
pub mod factory_flow;
pub mod feature_source;
pub mod feature_source_kind;
pub mod gitlab_scope;
pub mod gitlab_scope_part;
pub mod line;
pub mod line_only;
pub mod parked_tank;
pub mod shipping;
pub mod step;
pub mod step_requirement;
pub mod storage;

use crate::aggregates::floor_configuration::check::Check;
use crate::aggregates::floor_configuration::client::Client;
use crate::aggregates::floor_configuration::factory::Factory;
use crate::aggregates::floor_configuration::feature_source::FeatureSource;
use crate::aggregates::floor_configuration::gitlab_scope::GitlabScope;
use crate::aggregates::floor_configuration::line::Line;
use crate::label::Label;

/// The configuration of the floor as the owner writes it: it can still have faults, among them a label that is blank.
/// `validate_floor_configuration` tells them, or makes the `FloorPlan` of it.
#[derive(Debug, Clone, PartialEq)]
pub struct FloorConfiguration {
    pub gitlab: GitlabScope,
    pub feature_source: FeatureSource,
    pub factories: Vec<Factory>,
    /// In the order written; no two have the same key.
    pub lines: Vec<Line>,
    /// Main labels of lines, the first wins: which one decides the line of a work item that carries several.
    pub main_label_priority: Vec<Label>,
    pub checks: Vec<Check>,
    /// In the order written, where the first wins when a work item could belong to two; no two have the same key.
    pub clients: Vec<Client>,
    /// The factory the ore lies in; `None` shows no ore.
    pub ore_factory_name: Option<String>,
}
