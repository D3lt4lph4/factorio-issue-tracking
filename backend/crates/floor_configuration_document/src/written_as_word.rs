use factory_domain::aggregates::floor_configuration::factory_flow::FactoryFlow;
use factory_domain::aggregates::floor_configuration::feature_source_kind::FeatureSourceKind;
use factory_domain::aggregates::floor_configuration::shipping::Shipping;
use factory_domain::aggregates::floor_configuration::step_requirement::StepRequirement;

/// A closed list of the configuration, each member of which a document writes as a word.
pub trait WrittenAsWord: Copy + 'static {
    /// Every member of the list.
    const MEMBERS: &'static [Self];

    fn word(self) -> &'static str;

    /// `None` when the word is not on the list.
    fn of_word(word: &str) -> Option<Self> {
        Self::MEMBERS
            .iter()
            .copied()
            .find(|member: &Self| member.word() == word)
    }
}

impl WrittenAsWord for FactoryFlow {
    const MEMBERS: &'static [Self] = &[Self::Right, Self::Down, Self::Up];

    fn word(self) -> &'static str {
        match self {
            Self::Right => "right",
            Self::Down => "down",
            Self::Up => "up",
        }
    }
}

impl WrittenAsWord for FeatureSourceKind {
    const MEMBERS: &'static [Self] = &[Self::Epic, Self::LabelPrefix, Self::Parent];

    fn word(self) -> &'static str {
        match self {
            Self::Epic => "epic",
            Self::LabelPrefix => "label_prefix",
            Self::Parent => "parent",
        }
    }
}

impl WrittenAsWord for Shipping {
    const MEMBERS: &'static [Self] = &[Self::Rocket, Self::Train];

    fn word(self) -> &'static str {
        match self {
            Self::Rocket => "rocket",
            Self::Train => "train",
        }
    }
}

impl WrittenAsWord for StepRequirement {
    const MEMBERS: &'static [Self] = &[Self::MergeRequest, Self::Reviewer];

    fn word(self) -> &'static str {
        match self {
            Self::MergeRequest => "merge_request",
            Self::Reviewer => "reviewer",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_direction_of_a_factory_is_read_from_its_word() {
        assert_eq!(
            ["right", "down", "up"].map(FactoryFlow::of_word),
            [
                Some(FactoryFlow::Right),
                Some(FactoryFlow::Down),
                Some(FactoryFlow::Up)
            ]
        );
    }

    #[test]
    fn each_source_of_features_is_read_from_its_word() {
        assert_eq!(
            ["epic", "label_prefix", "parent"].map(FeatureSourceKind::of_word),
            [
                Some(FeatureSourceKind::Epic),
                Some(FeatureSourceKind::LabelPrefix),
                Some(FeatureSourceKind::Parent)
            ]
        );
    }

    #[test]
    fn each_way_of_shipping_is_read_from_its_word() {
        assert_eq!(
            ["rocket", "train"].map(Shipping::of_word),
            [Some(Shipping::Rocket), Some(Shipping::Train)]
        );
    }

    #[test]
    fn each_requirement_of_a_step_is_read_from_its_word() {
        assert_eq!(
            ["merge_request", "reviewer"].map(StepRequirement::of_word),
            [
                Some(StepRequirement::MergeRequest),
                Some(StepRequirement::Reviewer)
            ]
        );
    }
}
