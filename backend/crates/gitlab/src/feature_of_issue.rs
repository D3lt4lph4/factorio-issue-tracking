use factory_domain::feature::FeatureAtSource;
use factory_domain::feature_source::FeatureSource;
use serde::Deserialize;

use crate::error::GitlabError;

/// The epic of an issue, as the issue endpoints show it (Premium and Ultimate only).
#[derive(Debug, Deserialize)]
pub(crate) struct EpicJson {
    pub id: i64,
    pub title: String,
    pub url: Option<String>,
}

/// The features of an issue: its epic, or its labels starting with the prefix (the title is the rest of the label).
pub(crate) fn features_of_issue(
    source: &FeatureSource,
    epic: Option<&EpicJson>,
    labels: &[String],
) -> Result<Vec<FeatureAtSource>, GitlabError> {
    match source {
        FeatureSource::Epic => Ok(epic
            .map(|epic| FeatureAtSource {
                source_ref: epic.id.to_string(),
                title: epic.title.clone(),
                web_url: epic.url.clone(),
                state: None,
            })
            .into_iter()
            .collect()),
        FeatureSource::LabelPrefix { prefix } => Ok(labels
            .iter()
            .filter_map(|label| {
                let title = label.strip_prefix(prefix.as_str())?;
                (!title.is_empty()).then(|| FeatureAtSource {
                    source_ref: label.clone(),
                    title: title.to_string(),
                    web_url: None,
                    state: None,
                })
            })
            .collect()),
        FeatureSource::Parent => Err(GitlabError::ParentFeatureSourceNotSupported),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_epic_becomes_the_feature() {
        let epic = EpicJson {
            id: 7,
            title: "Billing".to_string(),
            url: Some("https://gitlab.example/groups/g/-/epics/1".to_string()),
        };
        let features = features_of_issue(&FeatureSource::Epic, Some(&epic), &[]).unwrap();
        assert_eq!(features[0].source_ref, "7");
        assert_eq!(features[0].title, "Billing");
        assert!(
            features_of_issue(&FeatureSource::Epic, None, &[])
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn labels_with_the_prefix_become_features_titled_by_the_rest() {
        let labels = [
            "dev::doing",
            "feature::Billing",
            "feature::",
            "feature::Portal",
        ]
        .map(String::from);
        let source = FeatureSource::LabelPrefix {
            prefix: "feature::".to_string(),
        };
        let features = features_of_issue(&source, None, &labels).unwrap();
        let titles: Vec<_> = features.iter().map(|f| f.title.as_str()).collect();
        assert_eq!(titles, ["Billing", "Portal"]);
        assert_eq!(features[0].source_ref, "feature::Billing");
    }

    #[test]
    fn parent_is_not_supported_yet() {
        let error = features_of_issue(&FeatureSource::Parent, None, &[]).unwrap_err();
        assert!(error.to_string().contains("not supported yet"));
    }
}
