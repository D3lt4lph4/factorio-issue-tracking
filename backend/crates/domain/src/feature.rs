use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// How the work items of one feature are found in GitLab.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum FeatureSource {
    Epic,
    LabelPrefix { prefix: String },
    Parent,
}

/// Whether a feature is still open at its source (an epic is open or closed in GitLab).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FeatureState {
    Opened,
    Closed,
}

impl FeatureState {
    /// As stored: `opened` or `closed`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Opened => "opened",
            Self::Closed => "closed",
        }
    }

    pub fn from_stored(text: &str) -> Option<Self> {
        match text {
            "opened" => Some(Self::Opened),
            "closed" => Some(Self::Closed),
            _ => None,
        }
    }
}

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
