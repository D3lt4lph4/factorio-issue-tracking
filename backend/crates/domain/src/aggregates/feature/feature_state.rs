/// Whether a feature is still open at its source (an epic is open or closed in GitLab).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeatureState {
    Opened,
    Closed,
}
