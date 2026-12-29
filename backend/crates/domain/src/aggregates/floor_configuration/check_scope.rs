/// The word that stands for every line where a configuration writes what a check applies to, in place of the key of
/// one line: no line may have it as its key.
pub const ALL_LINES: &str = "all";

/// What a check applies to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckScope {
    EveryLine,
    OneLine { line_key: String },
}

impl CheckScope {
    pub fn covers_line(&self, line_key: &str) -> bool {
        match self {
            Self::EveryLine => true,
            Self::OneLine {
                line_key: covered_line_key,
            } => covered_line_key == line_key,
        }
    }
}
