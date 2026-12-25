use factory_domain::feature_source::FeatureSource;

use crate::error::ConfigError;
use crate::floor_configuration_file::FeaturesFile;

pub fn validate_feature_source(features_file: &FeaturesFile) -> Result<FeatureSource, ConfigError> {
    match features_file.source.as_str() {
        "epic" => Ok(FeatureSource::Epic),
        "parent" => Ok(FeatureSource::Parent),
        "label_prefix" => match &features_file.prefix {
            Some(prefix) if !prefix.is_empty() => Ok(FeatureSource::LabelPrefix {
                prefix: prefix.clone(),
            }),
            _ => Err(ConfigError::LabelPrefixWithoutPrefix),
        },
        unknown_feature_source => Err(ConfigError::UnknownFeatureSource {
            feature_source: unknown_feature_source.to_string(),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(source: &str, prefix: Option<&str>) -> FeaturesFile {
        FeaturesFile {
            source: source.to_string(),
            prefix: prefix.map(str::to_string),
        }
    }

    #[test]
    fn label_prefix_requires_a_prefix() {
        let error = validate_feature_source(&file("label_prefix", None)).unwrap_err();
        assert!(matches!(error, ConfigError::LabelPrefixWithoutPrefix));
    }

    #[test]
    fn label_prefix_with_prefix_is_accepted() {
        let source = validate_feature_source(&file("label_prefix", Some("feature::"))).unwrap();
        assert_eq!(
            source,
            FeatureSource::LabelPrefix {
                prefix: "feature::".to_string()
            }
        );
    }

    #[test]
    fn unknown_source_is_rejected() {
        let error = validate_feature_source(&file("project", None)).unwrap_err();
        assert!(error.to_string().contains("`project`"));
    }
}
