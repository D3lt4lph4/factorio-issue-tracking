use factory_domain::feature::FeatureAtSource;
use factory_domain::feature_source::FeatureSource;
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
    pub(crate) fn of(feature_source: &'a FeatureSource) -> Result<Self, GitlabError> {
        match feature_source {
            FeatureSource::Epic => Ok(Self::Epic),
            FeatureSource::LabelPrefix { prefix } => Ok(Self::LabelPrefix(prefix)),
            FeatureSource::Parent => Err(GitlabError::ParentFeatureSourceNotSupported),
        }
    }
}

/// The features of an issue: its epic, or its labels starting with the prefix (the title is the rest of the label).
pub(crate) fn features_of_issue(
    readable_feature_source: &ReadableFeatureSource,
    epic_json: Option<&EpicJson>,
    labels: &[Label],
) -> Vec<FeatureAtSource> {
    match readable_feature_source {
        ReadableFeatureSource::Epic => epic_json.map(feature_of_epic).into_iter().collect(),
        ReadableFeatureSource::LabelPrefix(prefix) => labels
            .iter()
            .filter_map(|label| feature_of_label(label, prefix))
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

/// `None` for a label without the prefix, or holding nothing after it.
fn feature_of_label(label: &Label, prefix: &str) -> Option<FeatureAtSource> {
    let title: &str = label.after_prefix(prefix)?;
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

    #[test]
    fn the_epic_becomes_the_feature() {
        let epic_json: EpicJson = EpicJson {
            id: 7,
            title: "Billing".to_string(),
            url: Some("https://gitlab.example/groups/g/-/epics/1".to_string()),
        };
        let features: Vec<FeatureAtSource> =
            features_of_issue(&ReadableFeatureSource::Epic, Some(&epic_json), &[]);
        assert_eq!(features[0].source_ref, "7");
        assert_eq!(features[0].title, "Billing");
        assert!(features_of_issue(&ReadableFeatureSource::Epic, None, &[]).is_empty());
    }

    #[test]
    fn labels_with_the_prefix_become_features_titled_by_the_rest() {
        let labels: [Label; 4] = [
            "dev::doing",
            "feature::Billing",
            "feature::",
            "feature::Portal",
        ]
        .map(Label::from);
        let readable_feature_source: ReadableFeatureSource<'_> =
            ReadableFeatureSource::LabelPrefix("feature::");
        let features: Vec<FeatureAtSource> =
            features_of_issue(&readable_feature_source, None, &labels);
        let titles: Vec<&str> = features
            .iter()
            .map(|feature| feature.title.as_str())
            .collect();
        assert_eq!(titles, ["Billing", "Portal"]);
        assert_eq!(features[0].source_ref, "feature::Billing");
    }

    #[test]
    fn the_parent_of_an_issue_cannot_be_its_feature_yet() {
        let error: GitlabError = ReadableFeatureSource::of(&FeatureSource::Parent).unwrap_err();
        assert!(error.to_string().contains("not supported yet"));
    }
}
