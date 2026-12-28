use crate::computed::floor_plan::feature_source_plan::FeatureSourcePlan;

use crate::aggregates::floor_configuration::written_floor_configuration::WrittenFeatureSource;
use crate::computed::checks_of_configuration::configuration_fault::ConfigurationFault;
use crate::computed::checks_of_configuration::configuration_place::ConfigurationPlace;
use crate::computed::checks_of_configuration::validated::Validated;

pub fn validate_feature_source(
    written_feature_source: &WrittenFeatureSource,
) -> Validated<FeatureSourcePlan> {
    let features_place: ConfigurationPlace = ConfigurationPlace::section("features");
    match written_feature_source.source.as_str() {
        "epic" => Ok(FeatureSourcePlan::Epic),
        "parent" => Ok(FeatureSourcePlan::Parent),
        "label_prefix" => match &written_feature_source.label_prefix {
            Some(label_prefix) if !label_prefix.is_empty() => Ok(FeatureSourcePlan::LabelPrefix {
                label_prefix: label_prefix.clone(),
            }),
            _ => Err(vec![
                ConfigurationFault::FeatureSourceWithoutLabelPrefix
                    .at(features_place.key("label_prefix")),
            ]),
        },
        unknown_feature_source => Err(vec![
            ConfigurationFault::UnknownFeatureSource {
                feature_source: unknown_feature_source.to_string(),
            }
            .at(features_place.key("source")),
        ]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::computed::checks_of_configuration::test_refused_configuration::RefusedConfiguration;

    /// A feature source of that name, without a label prefix.
    fn written_feature_source(source: &str) -> WrittenFeatureSource {
        WrittenFeatureSource {
            source: source.to_string(),
            label_prefix: None,
        }
    }

    #[test]
    fn features_may_be_the_parents_of_work_items() {
        assert_eq!(
            validate_feature_source(&written_feature_source("parent")).unwrap(),
            FeatureSourcePlan::Parent
        );
    }

    #[test]
    fn features_told_by_a_label_prefix_without_naming_it_are_rejected() {
        let configuration_fault: ConfigurationFault =
            validate_feature_source(&written_feature_source("label_prefix")).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::FeatureSourceWithoutLabelPrefix
        ));
    }

    #[test]
    fn features_told_by_a_label_prefix_keep_it() {
        let written_feature_source: WrittenFeatureSource = WrittenFeatureSource {
            label_prefix: Some("feature::".to_string()),
            ..written_feature_source("label_prefix")
        };
        assert_eq!(
            validate_feature_source(&written_feature_source).unwrap(),
            FeatureSourcePlan::LabelPrefix {
                label_prefix: "feature::".to_string()
            }
        );
    }

    #[test]
    fn an_unknown_feature_source_is_rejected_naming_it() {
        let configuration_fault: ConfigurationFault =
            validate_feature_source(&written_feature_source("project")).only_fault();
        assert!(configuration_fault.to_string().contains("`project`"));
    }
}
