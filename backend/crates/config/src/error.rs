use std::path::PathBuf;

/// Everything that can be wrong with `factory.yaml`; each message names the line, step or check at fault.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("cannot read the configuration file {path}: {source}")]
    Read {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("the configuration is not valid YAML for the factory: {0}")]
    Parse(#[from] serde_yaml_ng::Error),
    #[error("the configuration has no line; at least one line is required")]
    NoLines,
    #[error("line `{line}` has no step; each line needs at least one step")]
    LineWithoutSteps { line: String },
    #[error("label `{label}` is used twice: by {first} and by {second}; labels must be unique")]
    DuplicateLabel {
        label: String,
        first: String,
        second: String,
    },
    #[error("step `{step}` of line `{line}` has places = {places}; places must be at least 1")]
    PlacesBelowOne {
        line: String,
        step: String,
        places: u32,
    },
    #[error(
        "step `{step}` of line `{line}` has expected_days = {days}; expected_days must be greater than 0"
    )]
    ExpectedDaysNotPositive {
        line: String,
        step: String,
        days: f64,
    },
    #[error(
        "step `{step}` of line `{line}` requires `{value}`; allowed values are merge_request, reviewer"
    )]
    UnknownRequirement {
        line: String,
        step: String,
        value: String,
    },
    #[error("the storage of line `{line}` has no name; give it one, for example name: Backlog")]
    StorageWithoutName { line: String },
    #[error(
        "storage `{storage}` of line `{line}` has capacity = 0; capacity must be at least 1, or left out for no limit"
    )]
    StorageCapacityZero { line: String, storage: String },
    #[error(
        "storage `{storage}` of line `{line}` has an empty priority_prefix; leave it out for the default \"priority::\""
    )]
    StoragePriorityPrefixEmpty { line: String, storage: String },
    #[error("line `{line}` feeds `{target}`, which is not a line in the configuration")]
    FeedsUnknownLine { line: String, target: String },
    #[error("line `{line}` feeds itself")]
    FeedsItself { line: String },
    #[error("lines feed each other in a cycle: {cycle}")]
    FeedsCycle { cycle: String },
    #[error("line `{line}` must have exactly one of `feeds` or `ends_at`, but has {found}")]
    LineDestination { line: String, found: &'static str },
    #[error("check `{check}` has an invalid pattern: {source}")]
    InvalidPattern { check: String, source: regex::Error },
    #[error("check `{check}` applies_to `{value}`, which is neither `all` nor a line")]
    UnknownCheckScope { check: String, value: String },
    #[error("features source `{value}` is unknown; allowed values are epic, label_prefix, parent")]
    UnknownFeatureSource { value: String },
    #[error(
        "features source `label_prefix` requires a `prefix`, for example prefix: \"feature::\""
    )]
    LabelPrefixWithoutPrefix,
    #[error(
        "gitlab {section}: `{path}` is not a full path; use names separated by single slashes, for example example-group/sub-group"
    )]
    InvalidGitlabPath { section: &'static str, path: String },
    #[error("gitlab {section}: `{path}` is listed twice")]
    DuplicateGitlabPath { section: &'static str, path: String },
    #[error("line `{line}` has an empty category; leave it out when the line has none")]
    CategoryEmpty { line: String },
    #[error(
        "category `{category}` is declared by two lines, `{first}` and `{second}`; a category names one line"
    )]
    DuplicateCategory {
        category: String,
        first: String,
        second: String,
    },
    #[error(
        "line `{line}` is only for the client `{client}`, which the `clients` section does not list"
    )]
    UnknownClient { line: String, client: String },
    #[error("client `{client}` has neither a label nor a project; give at least one")]
    ClientWithoutLabelOrProject { client: String },
    #[error("line `{line}` ships by `{value}`, which is unknown; allowed values are rocket, train")]
    UnknownShipping { line: String, value: String },
    #[error(
        "line `{line}` ships by train and is fed by line `{feeder}`; a line shipping by train is drawn as a column and cannot be fed"
    )]
    TrainLineIsFed { line: String, feeder: String },
    #[error(
        "line `{line}` ships by train and has exits; a line shipping by train is drawn as a column and cannot have exits"
    )]
    TrainLineWithExits { line: String },
    #[error("line `{line}` flows `{value}`, which is unknown; allowed values are down, up")]
    UnknownFlow { line: String, value: String },
    #[error(
        "line `{line}` says which way it flows but does not ship by train; only a line shipping by train is a column"
    )]
    FlowsWithoutTrain { line: String },
}
