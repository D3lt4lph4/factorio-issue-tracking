use factory_domain::aggregates::floor_configuration::line_only::LineOnly;
use serde::Serialize;
use ts_rs::TS;

/// A restriction of a line: it tells lines of the same main label apart. It restricts at least one of the two.
#[derive(Debug, Serialize, TS)]
#[ts(export, rename = "LineOnly")]
pub struct LineOnlyJson {
    /// The key of the client whose work items the line takes; `None` takes those of any client and of none.
    pub client: Option<String>,
    /// `Some(true)` takes only the work items created by e-mail, `Some(false)` only the others, `None` both.
    pub by_email: Option<bool>,
}

impl From<LineOnly> for LineOnlyJson {
    fn from(line_only: LineOnly) -> Self {
        let LineOnly { client, by_email }: LineOnly = line_only;
        Self { client, by_email }
    }
}
