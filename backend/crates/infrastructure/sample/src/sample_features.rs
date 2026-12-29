use factory_domain::aggregates::feature::Feature;
use factory_domain::aggregates::synced_work_item::SyncedWorkItem;
use factory_domain::aggregates::synced_work_item::feature_membership::FeatureMembership;

/// A feature some of the sample work items belong to.
#[derive(Debug, Clone, Copy)]
pub(crate) enum SampleFeature {
    Billing,
    Portal,
    Erp,
}

impl SampleFeature {
    const ALL: [Self; 3] = [Self::Billing, Self::Portal, Self::Erp];

    fn feature(self) -> Feature {
        let (feature_id, title): (&str, &str) = match self {
            Self::Billing => ("sample-billing", "Billing connector"),
            Self::Portal => ("sample-portal", "Client portal"),
            Self::Erp => ("sample-erp", "ERP sync"),
        };
        Feature {
            id: feature_id.to_string(),
            title: title.to_string(),
            web_url: None,
            state: None,
        }
    }

    pub(crate) fn feature_membership(self) -> FeatureMembership {
        FeatureMembership {
            feature_id: self.feature().id,
        }
    }
}

/// Those that one of these work items belongs to.
pub(crate) fn features_of(synced_work_items: &[SyncedWorkItem]) -> Vec<Feature> {
    SampleFeature::ALL
        .into_iter()
        .filter(|sample_feature: &SampleFeature| {
            synced_work_items
                .iter()
                .any(|synced_work_item: &SyncedWorkItem| {
                    synced_work_item
                        .feature_memberships
                        .contains(&sample_feature.feature_membership())
                })
        })
        .map(SampleFeature::feature)
        .collect()
}
