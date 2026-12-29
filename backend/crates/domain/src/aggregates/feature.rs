pub mod feature_state;

use crate::aggregates::feature::feature_state::FeatureState;

/// A group of work items across lines. It is never itself on a line.
#[derive(Debug, Clone, PartialEq)]
pub struct Feature {
    /// What names the feature at its source: the id of the epic, the whole label, or the id of the parent.
    pub id: String,
    pub title: String,
    pub web_url: Option<String>,
    /// `None` when the source tells no state (a label), or when it has not been read yet.
    pub state: Option<FeatureState>,
}
