//! Saved configurations of one line, for the tests of the use cases.

use chrono::{DateTime, TimeZone, Utc};
use factory_floor_configuration_document::json_document::floor_configuration_in_document;

use crate::ports::repositories::floor_configuration_repository::SavedFloorConfiguration;

pub const SOUND_DOCUMENT: &str = r#"{
    "gitlab": { "groups": ["example-group"] },
    "features": { "source": "epic" },
    "factories": [{ "name": "Main", "zone": "A1" }],
    "lines": { "development": {
        "name": "Development", "factory": "Main", "main_label": "cat::dev", "ends_at": "released",
        "steps": [{ "name": "Doing", "label": "dev::doing", "place_count": 1, "expected_days": 1 }]
    } }
}"#;

/// The configuration of `SOUND_DOCUMENT`, but for the groups it reads from GitLab.
pub fn document_reading_groups(group_paths: &[&str]) -> String {
    SOUND_DOCUMENT.replace(r#"["example-group"]"#, &format!("{group_paths:?}"))
}

/// The checks refuse it.
pub fn document_with_a_step_without_a_place() -> String {
    SOUND_DOCUMENT.replace(r#""place_count": 1"#, r#""place_count": 0"#)
}

/// It writes no configuration: its source of features is not one there is.
pub fn document_with_an_unknown_feature_source() -> String {
    SOUND_DOCUMENT.replace(r#""epic""#, r#""tarot""#)
}

/// As a repository gives it back.
pub fn configuration_saved_with(document: &str) -> SavedFloorConfiguration {
    let saved_at: DateTime<Utc> = Utc.with_ymd_and_hms(2026, 12, 1, 0, 0, 0).unwrap();
    SavedFloorConfiguration {
        // Nothing here depends on the number under which it was saved.
        id: 1,
        saved_at,
        floor_configuration: floor_configuration_in_document(document),
    }
}
