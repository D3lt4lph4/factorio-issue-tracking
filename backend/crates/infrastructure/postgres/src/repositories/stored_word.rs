use factory_domain::aggregates::feature::feature_state::FeatureState;
use factory_domain::aggregates::sync_run::sync_state::SyncState;
use factory_domain::aggregates::synced_work_item::label_change::LabelAction;

/// A domain value kept in a text column as one word, for example a label action as `removed`.
pub(crate) trait StoredWord: Copy + 'static {
    const EVERY_VALUE: &'static [Self];

    fn stored_word(self) -> &'static str;

    /// The value `word` stands for; `column` is where it was read, for the error when no value has that word.
    fn from_stored_word(word: &str, column: &str) -> Result<Self, sqlx::Error> {
        Self::EVERY_VALUE
            .iter()
            .copied()
            .find(|known_value: &Self| known_value.stored_word() == word)
            .ok_or_else(|| sqlx::Error::ColumnDecode {
                index: column.to_string(),
                source: format!("the database holds `{word}`, which the program does not know")
                    .into(),
            })
    }
}

impl StoredWord for FeatureState {
    const EVERY_VALUE: &'static [Self] = &[Self::Opened, Self::Closed];

    fn stored_word(self) -> &'static str {
        match self {
            Self::Opened => "opened",
            Self::Closed => "closed",
        }
    }
}

impl StoredWord for LabelAction {
    const EVERY_VALUE: &'static [Self] = &[Self::Added, Self::Removed];

    fn stored_word(self) -> &'static str {
        match self {
            Self::Added => "added",
            Self::Removed => "removed",
        }
    }
}

impl StoredWord for SyncState {
    const EVERY_VALUE: &'static [Self] = &[Self::Running, Self::Succeeded, Self::Failed];

    fn stored_word(self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stored_word_is_read_back_as_the_value_it_was_written_for() {
        for sync_state in SyncState::EVERY_VALUE {
            let read_back_sync_state: Result<SyncState, sqlx::Error> =
                SyncState::from_stored_word(sync_state.stored_word(), "state");
            assert_eq!(read_back_sync_state.unwrap(), *sync_state);
        }
    }

    #[test]
    fn the_error_about_an_unknown_word_names_it_with_its_column() {
        let message: String = FeatureState::from_stored_word("paused", "state")
            .unwrap_err()
            .to_string();
        assert!(
            message.contains("state") && message.contains("`paused`"),
            "{message}"
        );
    }
}
