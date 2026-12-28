use serde::{Deserialize, Serialize};

/// Whether a feature is still open at its source (an epic is open or closed in GitLab).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FeatureState {
    Opened,
    Closed,
}
