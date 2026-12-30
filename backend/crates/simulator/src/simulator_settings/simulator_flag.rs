/// A setting that can be given on the command line or, failing that, in the environment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimulatorFlag {
    ListeningAddress,
    Port,
    Seed,
    AdvanceEverySeconds,
    Config,
    DatabaseUrl,
    OpenWorkItemsPerFeedingLine,
    StoredWorkItems,
    ClosedWorkItemsPerLine,
    Features,
    HistoryDays,
}

impl SimulatorFlag {
    pub const ALL: [Self; 11] = [
        Self::ListeningAddress,
        Self::Port,
        Self::Seed,
        Self::AdvanceEverySeconds,
        Self::Config,
        Self::DatabaseUrl,
        Self::OpenWorkItemsPerFeedingLine,
        Self::StoredWorkItems,
        Self::ClosedWorkItemsPerLine,
        Self::Features,
        Self::HistoryDays,
    ];

    /// How it is written on the command line.
    pub fn flag_name(self) -> &'static str {
        match self {
            Self::ListeningAddress => "--listening-address",
            Self::Port => "--port",
            Self::Seed => "--seed",
            Self::AdvanceEverySeconds => "--advance-every-seconds",
            Self::Config => "--config",
            Self::DatabaseUrl => "--database-url",
            Self::OpenWorkItemsPerFeedingLine => "--open-work-items-per-feeding-line",
            Self::StoredWorkItems => "--stored-work-items",
            Self::ClosedWorkItemsPerLine => "--closed-work-items-per-line",
            Self::Features => "--features",
            Self::HistoryDays => "--history-days",
        }
    }

    pub fn environment_variable(self) -> &'static str {
        match self {
            Self::ListeningAddress => "SIMULATOR_LISTENING_ADDRESS",
            Self::Port => "SIMULATOR_PORT",
            Self::Seed => "SIMULATOR_SEED",
            Self::AdvanceEverySeconds => "SIMULATOR_ADVANCE_EVERY_SECONDS",
            Self::Config => "FACTORY_CONFIG",
            Self::DatabaseUrl => "DATABASE_URL",
            Self::OpenWorkItemsPerFeedingLine => "SIMULATOR_OPEN_WORK_ITEMS_PER_FEEDING_LINE",
            Self::StoredWorkItems => "SIMULATOR_STORED_WORK_ITEMS",
            Self::ClosedWorkItemsPerLine => "SIMULATOR_CLOSED_WORK_ITEMS_PER_LINE",
            Self::Features => "SIMULATOR_FEATURES",
            Self::HistoryDays => "SIMULATOR_HISTORY_DAYS",
        }
    }
}
