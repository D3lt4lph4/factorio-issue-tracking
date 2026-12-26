use std::path::PathBuf;

/// The settings read from environment variables at start-up.
#[derive(Debug)]
pub struct Environment {
    pub database_url: String,
    /// `factory.yaml`: read only when the database holds no configuration yet.
    pub floor_configuration_path: PathBuf,
    pub gitlab_url: Option<String>,
    pub gitlab_token: Option<String>,
    /// `FACTORY_SAMPLE_DATA=1`: fill an empty database with a made-up floor.
    pub fills_with_sample_work_items: bool,
}

#[derive(Debug, thiserror::Error)]
#[error("the environment variable {0} is required but not set")]
pub struct EnvironmentError(&'static str);

impl Environment {
    pub fn from_env() -> Result<Self, EnvironmentError> {
        Ok(Self {
            database_url: required("DATABASE_URL")?,
            floor_configuration_path: PathBuf::from(required("FACTORY_CONFIG")?),
            gitlab_url: optional("GITLAB_URL"),
            gitlab_token: optional("GITLAB_TOKEN"),
            fills_with_sample_work_items: optional("FACTORY_SAMPLE_DATA").as_deref() == Some("1"),
        })
    }
}

fn required(name: &'static str) -> Result<String, EnvironmentError> {
    optional(name).ok_or(EnvironmentError(name))
}

/// An empty value counts as not set.
fn optional(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .filter(|setting: &String| !setting.is_empty())
}
