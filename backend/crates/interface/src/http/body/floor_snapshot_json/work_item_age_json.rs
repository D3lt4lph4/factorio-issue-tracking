use factory_domain::computed::age_of_work_item::AgeTone;
use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, rename = "AgeTone")]
pub enum AgeToneJson {
    /// At most the expected time.
    Within,
    /// More than expected, at most twice.
    UpToTwice,
    Beyond,
}

impl From<AgeTone> for AgeToneJson {
    fn from(age_tone: AgeTone) -> Self {
        match age_tone {
            AgeTone::Within => Self::Within,
            AgeTone::UpToTwice => Self::UpToTwice,
            AgeTone::Beyond => Self::Beyond,
        }
    }
}
