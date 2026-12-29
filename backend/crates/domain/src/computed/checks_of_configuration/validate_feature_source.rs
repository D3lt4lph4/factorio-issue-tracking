use crate::computed::floor_plan::feature_source_plan::FeatureSourcePlan;

use crate::aggregates::floor_configuration::feature_source::FeatureSource;
use crate::aggregates::floor_configuration::feature_source_kind::FeatureSourceKind;
use crate::computed::checks_of_configuration::configuration_fault::ConfigurationFault;
use crate::computed::checks_of_configuration::configuration_place::ConfigurationPlace;
use crate::computed::checks_of_configuration::validated::Validated;

pub fn validate_feature_source(feature_source: &FeatureSource) -> Validated<FeatureSourcePlan> {
    let features_place: ConfigurationPlace = ConfigurationPlace::section("features");
    match feature_source.kind {
        FeatureSourceKind::Epic => Ok(FeatureSourcePlan::Epic),
        FeatureSourceKind::Parent => Ok(FeatureSourcePlan::Parent),
        FeatureSourceKind::LabelPrefix => match &feature_source.label_prefix {
            Some(label_prefix) if !label_prefix.is_empty() => Ok(FeatureSourcePlan::LabelPrefix {
                label_prefix: label_prefix.clone(),
            }),
            _ => Err(vec![
                ConfigurationFault::FeatureSourceWithoutLabelPrefix
                    .at(features_place.key("label_prefix")),
            ]),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::computed::checks_of_configuration::test_refused_configuration::RefusedConfiguration;

    /// A feature source of that kind, without a label prefix.
    fn feature_source_without_label_prefix(kind: FeatureSourceKind) -> FeatureSource {
        FeatureSource {
            kind,
            label_prefix: None,
        }
    }

    #[test]
    fn features_may_be_the_parents_of_work_items() {
        assert_eq!(
            validate_feature_source(&feature_source_without_label_prefix(
                FeatureSourceKind::Parent
            ))
            .unwrap(),
            FeatureSourcePlan::Parent
        );
    }

    #[test]
    fn features_told_by_a_label_prefix_without_naming_it_are_rejected() {
        let configuration_fault: ConfigurationFault = validate_feature_source(
            &feature_source_without_label_prefix(FeatureSourceKind::LabelPrefix),
        )
        .only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::FeatureSourceWithoutLabelPrefix
        ));
    }

    #[test]
    fn features_told_by_a_label_prefix_keep_it() {
        let feature_source: FeatureSource = FeatureSource {
            label_prefix: Some("feature::".to_string()),
            ..feature_source_without_label_prefix(FeatureSourceKind::LabelPrefix)
        };
        assert_eq!(
            validate_feature_source(&feature_source).unwrap(),
            FeatureSourcePlan::LabelPrefix {
                label_prefix: "feature::".to_string()
            }
        );
    }
}
