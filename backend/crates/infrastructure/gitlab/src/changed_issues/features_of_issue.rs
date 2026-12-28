use factory_domain::aggregates::feature::FeatureAtSource;
use factory_domain::computed::floor_plan::feature_source_plan::FeatureSourcePlan;
use factory_domain::label::Label;
use serde::Deserialize;

use crate::error::GitlabError;

/// The epic of an issue, as the issue endpoints show it (Premium and Ultimate only).
#[derive(Debug, Deserialize)]
pub(crate) struct EpicJson {
    pub id: i64,
    pub title: String,
    pub url: Option<String>,
}

/// The feature sources the client can read: `parent` is not among them yet.
#[derive(Debug)]
pub(crate) enum ReadableFeatureSource<'a> {
    Epic,
    LabelPrefix(&'a str),
}

impl<'a> ReadableFeatureSource<'a> {
    pub(crate) fn of(feature_source: &'a FeatureSourcePlan) -> Result<Self, GitlabError> {
        match feature_source {
            FeatureSourcePlan::Epic => Ok(Self::Epic),
            FeatureSourcePlan::LabelPrefix { label_prefix } => Ok(Self::LabelPrefix(label_prefix)),
            FeatureSourcePlan::Parent => Err(GitlabError::ParentFeatureSourceNotSupported),
        }
    }
}

/// The features of an issue: its epic, or its labels starting with the label prefix (the title is the rest of the label).
pub(crate) fn features_of_issue(
    readable_feature_source: &ReadableFeatureSource,
    epic_json: Option<&EpicJson>,
    labels: &[Label],
) -> Vec<FeatureAtSource> {
    match readable_feature_source {
        ReadableFeatureSource::Epic => epic_json.map(feature_of_epic).into_iter().collect(),
        ReadableFeatureSource::LabelPrefix(label_prefix) => labels
            .iter()
            .filter_map(|label: &Label| feature_of_label(label, label_prefix))
            .collect(),
    }
}

fn feature_of_epic(epic_json: &EpicJson) -> FeatureAtSource {
    FeatureAtSource {
        source_ref: epic_json.id.to_string(),
        title: epic_json.title.clone(),
        web_url: epic_json.url.clone(),
        state: None,
    }
}

/// `None` for a label without the label prefix, or holding nothing after it.
fn feature_of_label(label: &Label, label_prefix: &str) -> Option<FeatureAtSource> {
    let title: &str = label.after_prefix(label_prefix)?;
    if title.is_empty() {
        return None;
    }
    Some(FeatureAtSource {
        source_ref: label.to_string(),
        title: title.to_string(),
        web_url: None,
        state: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const NO_LABELS: [Label; 0] = [];

    /// The features of an issue that has no epic and these labels, when `feature::` labels name the features.
    fn features_told_by_labels(labels: &[&str]) -> Vec<FeatureAtSource> {
        let labels: Vec<Label> = labels.iter().copied().map(Label::from).collect();
        features_of_issue(
            &ReadableFeatureSource::LabelPrefix("feature::"),
            None,
            &labels,
        )
    }

    #[test]
    fn the_epic_becomes_the_feature() {
        let epic_id: i64 = 7;
        let epic_json: EpicJson = EpicJson {
            id: epic_id,
            title: "Billing".to_string(),
            url: Some("https://gitlab.example/groups/g/-/epics/1".to_string()),
        };
        let features: Vec<FeatureAtSource> =
            features_of_issue(&ReadableFeatureSource::Epic, Some(&epic_json), &NO_LABELS);
        assert_eq!(features[0].source_ref, epic_id.to_string());
        assert_eq!(features[0].title, "Billing");
    }

    #[test]
    fn an_issue_without_an_epic_has_no_feature_when_epics_are_the_features() {
        let features: Vec<FeatureAtSource> =
            features_of_issue(&ReadableFeatureSource::Epic, None, &NO_LABELS);
        assert!(features.is_empty());
    }

    #[test]
    fn labels_with_the_prefix_become_features_titled_by_the_rest() {
        let titles: Vec<String> = features_told_by_labels(&["feature::Billing", "feature::Portal"])
            .into_iter()
            .map(|feature: FeatureAtSource| feature.title)
            .collect();
        assert_eq!(titles, ["Billing", "Portal"]);
    }

    #[test]
    fn a_feature_told_by_a_label_is_known_by_the_whole_label() {
        let features: Vec<FeatureAtSource> = features_told_by_labels(&["feature::Billing"]);
        assert_eq!(features[0].source_ref, "feature::Billing");
    }

    #[test]
    fn a_label_without_the_prefix_is_no_feature() {
        assert!(features_told_by_labels(&["dev::doing"]).is_empty());
    }

    #[test]
    fn a_label_with_nothing_after_the_prefix_is_no_feature() {
        assert!(features_told_by_labels(&["feature::"]).is_empty());
    }

    #[test]
    fn the_parent_of_an_issue_cannot_be_its_feature_yet() {
        let error: GitlabError = ReadableFeatureSource::of(&FeatureSourcePlan::Parent).unwrap_err();
        assert!(error.to_string().contains("not supported yet"));
    }
}
