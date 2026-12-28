use serde::Serialize;
use ts_rs::TS;

use crate::aggregates::floor_configuration::line_only::LineOnly;
use crate::aggregates::floor_configuration::shipping::Shipping;
use crate::computed::floor_plan::exit_plan::Exit;
use crate::computed::floor_plan::line_destination::LineDestination;
use crate::computed::floor_plan::parked_tank_plan::ParkedTank;
use crate::computed::floor_plan::step_plan::Step;
use crate::computed::floor_plan::storage_plan::Storage;
use crate::label::Label;

/// A process pipeline made of steps, for example functional requirements or development.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Line {
    /// The key of the line in the configuration file, for example `development`.
    pub key: String,
    pub name: String,
    /// The name of the factory the line stands in, for example `From clients`.
    pub factory_name: String,
    pub steps: Vec<Step>,
    pub exits: Vec<Exit>,
    /// Where items wait before the first step until they are started; `None` when the line has none.
    pub storage: Option<Storage>,
    /// The label that puts a work item on this line, for example `cat::dev`. Lines may share one when their restrictions
    /// never take the same work item, with at most one line without a restriction.
    pub main_label: Label,
    /// Which work items the line takes among those of its main label; `None` takes those no restricted line takes.
    pub only: Option<LineOnly>,
    /// What carries away the finished work items of a line that ends.
    pub ships_by: Shipping,
    /// The name under which the line is drawn with its neighbours of the same group, for example `From clients`; `None` for none.
    pub group: Option<String>,
    /// The tanks for the work items of the line set aside, in the order of the file; empty when the line has none.
    pub parked_tanks: Vec<ParkedTank>,
    pub destination: LineDestination,
}
