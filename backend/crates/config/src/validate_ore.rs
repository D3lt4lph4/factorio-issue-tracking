use factory_domain::ore_source::OreSource;

use crate::error::ConfigError;
use crate::factory_file::OreFile;

/// The `ore` section is optional; when given, its prefix must not be empty.
pub fn validate_ore(file: Option<&OreFile>) -> Result<Option<OreSource>, ConfigError> {
    match file {
        None => Ok(None),
        Some(file) if file.prefix.trim().is_empty() => Err(ConfigError::OrePrefixEmpty),
        Some(file) => Ok(Some(OreSource {
            prefix: file.prefix.clone(),
        })),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(prefix: &str) -> OreFile {
        OreFile {
            prefix: prefix.to_string(),
        }
    }

    #[test]
    fn no_section_gives_no_ore() {
        assert_eq!(validate_ore(None).unwrap(), None);
    }

    #[test]
    fn a_prefix_is_kept() {
        let ore = validate_ore(Some(&file("cat::"))).unwrap().unwrap();
        assert_eq!(ore.prefix, "cat::");
    }

    #[test]
    fn an_empty_prefix_is_rejected() {
        let error = validate_ore(Some(&file(" "))).unwrap_err();
        assert!(matches!(error, ConfigError::OrePrefixEmpty));
    }
}
