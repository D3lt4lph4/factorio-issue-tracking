/// A setting that can be given on the command line or, failing that, in the environment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimulatorFlag {
    Port,
    Seed,
    AdvanceEverySeconds,
    Config,
    DatabaseUrl,
    OpenItemsPerFeedingLine,
    StoredItems,
    ClosedItemsPerLine,
    Features,
    HistoryDays,
}

impl SimulatorFlag {
    pub const ALL: [Self; 10] = [
        Self::Port,
        Self::Seed,
        Self::AdvanceEverySeconds,
        Self::Config,
        Self::DatabaseUrl,
        Self::OpenItemsPerFeedingLine,
        Self::StoredItems,
        Self::ClosedItemsPerLine,
        Self::Features,
        Self::HistoryDays,
    ];

    /// How it is written on the command line.
    pub fn flag_name(self) -> &'static str {
        match self {
            Self::Port => "--port",
            Self::Seed => "--seed",
            Self::AdvanceEverySeconds => "--advance-every-seconds",
            Self::Config => "--config",
            Self::DatabaseUrl => "--database-url",
            Self::OpenItemsPerFeedingLine => "--open-items-per-feeding-line",
            Self::StoredItems => "--stored-items",
            Self::ClosedItemsPerLine => "--closed-items-per-line",
            Self::Features => "--features",
            Self::HistoryDays => "--history-days",
        }
    }

    pub fn environment_variable(self) -> &'static str {
        match self {
            Self::Port => "SIMULATOR_PORT",
            Self::Seed => "SIMULATOR_SEED",
            Self::AdvanceEverySeconds => "SIMULATOR_ADVANCE_EVERY_SECONDS",
            Self::Config => "FACTORY_CONFIG",
            Self::DatabaseUrl => "DATABASE_URL",
            Self::OpenItemsPerFeedingLine => "SIMULATOR_OPEN_ITEMS_PER_FEEDING_LINE",
            Self::StoredItems => "SIMULATOR_STORED_ITEMS",
            Self::ClosedItemsPerLine => "SIMULATOR_CLOSED_ITEMS_PER_LINE",
            Self::Features => "SIMULATOR_FEATURES",
            Self::HistoryDays => "SIMULATOR_HISTORY_DAYS",
        }
    }
}
