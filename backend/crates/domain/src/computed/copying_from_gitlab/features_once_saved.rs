use crate::aggregates::feature::Feature;

/// The features kept once these are saved: those not read stay as they are, then come those read. A read one is kept as it
/// was read, but one read without a state (as an issue names its epic) keeps the state and the address it had: only the
/// list of open features tells them.
pub fn features_once_saved(known_features: &[Feature], read_features: &[Feature]) -> Vec<Feature> {
    let mut features: Vec<Feature> = known_features.to_vec();
    for read_feature in read_features {
        let known_feature: Option<&Feature> = known_features
            .iter()
            .find(|known_feature: &&Feature| known_feature.id == read_feature.id);
        features.retain(|feature: &Feature| feature.id != read_feature.id);
        features.push(feature_once_saved(known_feature, read_feature));
    }
    features
}

fn feature_once_saved(known_feature: Option<&Feature>, read_feature: &Feature) -> Feature {
    match known_feature {
        Some(known_feature) if read_feature.state.is_none() && known_feature.state.is_some() => {
            Feature {
                title: read_feature.title.clone(),
                ..known_feature.clone()
            }
        }
        _ => read_feature.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aggregates::feature::feature_state::FeatureState;
    use crate::test_fixtures::*;

    const FEATURE_ID: &str = "41";
    const OTHER_FEATURE_ID: &str = "52";

    /// As the list of open features tells it.
    fn open_feature() -> Feature {
        Feature {
            web_url: Some("https://gitlab.example/epics/41".to_string()),
            ..feature(FEATURE_ID).in_state(FeatureState::Opened)
        }
    }

    /// As an issue names it: without a state, with a path for address.
    fn feature_named_by_issue() -> Feature {
        Feature {
            title: "Renamed".to_string(),
            web_url: Some("/epics/41".to_string()),
            ..feature(FEATURE_ID)
        }
    }

    #[test]
    fn a_feature_never_read_before_is_kept_as_it_was_read() {
        assert_eq!(
            features_once_saved(&[], &[feature_named_by_issue()]),
            [feature_named_by_issue()]
        );
    }

    #[test]
    fn a_feature_read_with_a_state_replaces_the_one_that_was_known() {
        assert_eq!(
            features_once_saved(&[feature_named_by_issue()], &[open_feature()]),
            [open_feature()]
        );
    }

    #[test]
    fn a_feature_read_without_a_state_keeps_the_state_and_the_address_it_had() {
        assert_eq!(
            features_once_saved(&[open_feature()], &[feature_named_by_issue()]),
            [Feature {
                title: "Renamed".to_string(),
                ..open_feature()
            }]
        );
    }

    #[test]
    fn a_feature_whose_state_was_never_told_takes_the_address_read_last() {
        assert_eq!(
            features_once_saved(&[feature(FEATURE_ID)], &[feature_named_by_issue()]),
            [feature_named_by_issue()]
        );
    }

    #[test]
    fn a_feature_that_is_not_read_stays_as_it_was() {
        assert_eq!(
            features_once_saved(&[open_feature()], &[feature(OTHER_FEATURE_ID)]),
            [open_feature(), feature(OTHER_FEATURE_ID)]
        );
    }

    #[test]
    fn a_feature_named_twice_in_one_reading_is_kept_once() {
        assert_eq!(
            features_once_saved(&[], &[feature(FEATURE_ID), feature(FEATURE_ID)]),
            [feature(FEATURE_ID)]
        );
    }
}
