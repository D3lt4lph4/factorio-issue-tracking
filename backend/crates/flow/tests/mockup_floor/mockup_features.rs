//! The features of the mock-up.

use factory_domain::aggregates::feature::Feature;

use crate::mockup_instants::now;

pub const BILLING_FEATURE_ID: i64 = 1;
pub const PORTAL_FEATURE_ID: i64 = 2;
pub const ERP_FEATURE_ID: i64 = 3;

pub fn mockup_features() -> Vec<Feature> {
    vec![
        feature(BILLING_FEATURE_ID, "Billing connector"),
        feature(PORTAL_FEATURE_ID, "Client portal"),
        feature(ERP_FEATURE_ID, "ERP sync"),
    ]
}

fn feature(id: i64, title: &str) -> Feature {
    Feature {
        id,
        source_ref: id.to_string(),
        title: title.to_string(),
        web_url: None,
        state: None,
        synced_at: now(),
    }
}
