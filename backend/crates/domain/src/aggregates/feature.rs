pub mod feature_state;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::aggregates::feature::feature_state::FeatureState;

/// A group of work items across lines. It is never itself on a line.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Feature {
    pub id: i64,
    /// What identifies the feature at its source: epic id, full label or parent id.
    pub source_ref: String,
    pub title: String,
    pub web_url: Option<String>,
    /// `None` when the source tells no state (a label), or when it has not been read yet.
    pub state: Option<FeatureState>,
    pub synced_at: DateTime<Utc>,
}

/// A feature as found in GitLab, before the database gave it an id.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FeatureAtSource {
    /// What identifies the feature at its source: epic id or full label.
    pub source_ref: String,
    pub title: String,
    pub web_url: Option<String>,
    pub state: Option<FeatureState>,
}
