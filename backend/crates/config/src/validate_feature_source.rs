use factory_domain::feature_source::FeatureSource;

use crate::configuration_fault::ConfigurationFault;
use crate::configuration_place::ConfigurationPlace;
use crate::validated::Validated;
use crate::written_floor_configuration::WrittenFeatureSource;

pub fn validate_feature_source(
    written_feature_source: &WrittenFeatureSource,
) -> Validated<FeatureSource> {
    let features_place: ConfigurationPlace = ConfigurationPlace::section("features");
    match written_feature_source.source.as_str() {
        "epic" => Ok(FeatureSource::Epic),
        "parent" => Ok(FeatureSource::Parent),
        "label_prefix" => match &written_feature_source.prefix {
            Some(prefix) if !prefix.is_empty() => Ok(FeatureSource::LabelPrefix {
                prefix: prefix.clone(),
            }),
            _ => Err(vec![
                ConfigurationFault::LabelPrefixWithoutPrefix.at(features_place.key("prefix")),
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
    use crate::test_refused_configuration::RefusedConfiguration;

    fn written(source: &str, prefix: Option<&str>) -> WrittenFeatureSource {
        WrittenFeatureSource {
            source: source.to_string(),
            prefix: prefix.map(str::to_string),
        }
    }

    #[test]
    fn label_prefix_requires_a_prefix() {
        let configuration_fault: ConfigurationFault =
            validate_feature_source(&written("label_prefix", None)).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::LabelPrefixWithoutPrefix
        ));
    }

    #[test]
    fn label_prefix_with_prefix_is_accepted() {
        let source: FeatureSource =
            validate_feature_source(&written("label_prefix", Some("feature::"))).unwrap();
        assert_eq!(
            source,
            FeatureSource::LabelPrefix {
                prefix: "feature::".to_string()
            }
        );
    }

    #[test]
    fn unknown_source_is_rejected() {
        let configuration_fault: ConfigurationFault =
            validate_feature_source(&written("project", None)).only_fault();
        assert!(configuration_fault.to_string().contains("`project`"));
    }
}
