use factory_domain::zone::Zone;

/// Everything the checks can find wrong in a written configuration; each message names the factory, line, step or check at fault.
#[derive(Debug, Clone, thiserror::Error)]
pub enum ConfigurationFault {
    #[error("the configuration does not have the expected shape: {reason}")]
    UnexpectedShape { reason: String },
    #[error("the configuration has no line; at least one line is required")]
    NoLines,
    #[error("line `{line_key}` has no step; each line needs at least one step")]
    LineWithoutSteps { line_key: String },
    #[error(
        "label `{label}` is used twice: by {first_use} and by {second_use}; labels must be unique"
    )]
    DuplicateLabel {
        label: String,
        first_use: String,
        second_use: String,
    },
    #[error(
        "step `{step_name}` of line `{line_key}` has places = {places}; places must be at least 1"
    )]
    PlacesBelowOne {
        line_key: String,
        step_name: String,
        places: u32,
    },
    #[error(
        "step `{step_name}` of line `{line_key}` has expected_days = {expected_days}; expected_days must be greater than 0"
    )]
    ExpectedDaysNotPositive {
        line_key: String,
        step_name: String,
        expected_days: f64,
    },
    #[error(
        "step `{step_name}` of line `{line_key}` requires `{requirement}`; allowed values are merge_request, reviewer"
    )]
    UnknownRequirement {
        line_key: String,
        step_name: String,
        requirement: String,
    },
    #[error("{line_part} {line_part_number} of line `{line_key}` has no name; give it one")]
    LinePartWithoutName {
        line_key: String,
        /// `step`, `exit` or `parked tank`.
        line_part: &'static str,
        /// From 1.
        line_part_number: usize,
    },
    #[error(
        "{line_part} {line_part_number} of line `{line_key}` has no label; write the GitLab label that puts a work item in it"
    )]
    LinePartWithoutLabel {
        line_key: String,
        /// `step`, `exit` or `parked tank`.
        line_part: &'static str,
        /// From 1.
        line_part_number: usize,
    },
    #[error("the storage of line `{line_key}` has no name; give it one, for example name: Backlog")]
    StorageWithoutName { line_key: String },
    #[error(
        "storage `{storage_name}` of line `{line_key}` has capacity = 0; capacity must be at least 1, or left out for no limit"
    )]
    StorageCapacityZero {
        line_key: String,
        storage_name: String,
    },
    #[error(
        "storage `{storage_name}` of line `{line_key}` has an empty priority_prefix; leave it out for the default \"priority::\""
    )]
    StoragePriorityPrefixEmpty {
        line_key: String,
        storage_name: String,
    },
    #[error(
        "line `{line_key}` feeds `{target_line_key}`, which is not a line in the configuration"
    )]
    FeedsUnknownLine {
        line_key: String,
        target_line_key: String,
    },
    #[error("line `{line_key}` feeds itself")]
    FeedsItself { line_key: String },
    #[error("lines feed each other in a cycle: {cycle}")]
    FeedsCycle { cycle: String },
    #[error(
        "line `{line_key}` must have exactly one of `feeds` or `ends_at`, but has {keys_given}"
    )]
    LineDestination {
        line_key: String,
        keys_given: &'static str,
    },
    #[error(
        "a line has the key `all`, which in a check stands for every line; give the line another key"
    )]
    LineKeyedAll,
    #[error("check {check_number} has no name; give it one, for example name: Task identifier")]
    CheckWithoutName {
        /// From 1.
        check_number: usize,
    },
    #[error("check `{check_name}` has an invalid pattern: {source}")]
    InvalidPattern {
        check_name: String,
        source: regex::Error,
    },
    #[error("check `{check_name}` applies_to `{check_scope}`, which is neither `all` nor a line")]
    UnknownCheckScope {
        check_name: String,
        check_scope: String,
    },
    #[error(
        "features source `{feature_source}` is unknown; allowed values are epic, label_prefix, parent"
    )]
    UnknownFeatureSource { feature_source: String },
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
    #[error("line `{line_key}` has an empty category; leave it out when the line has none")]
    CategoryEmpty { line_key: String },
    #[error(
        "category `{category}` is declared by two lines, `{first_line_key}` and `{second_line_key}`; a category names one line"
    )]
    DuplicateCategory {
        category: String,
        first_line_key: String,
        second_line_key: String,
    },
    #[error(
        "line `{line_key}` is only for the client `{client_key}`, which the `clients` section does not list"
    )]
    UnknownClient {
        line_key: String,
        client_key: String,
    },
    #[error(
        "line `{line_key}` has an `only` that restricts nothing; name a client, by_email or no_other_category: true in it, or leave it out"
    )]
    OnlyWithoutRestriction { line_key: String },
    #[error(
        "client `{client_key}`: the project `{path}` is not a full path; use names separated by single slashes, for example example-group/sub-group"
    )]
    InvalidClientProject { client_key: String, path: String },
    #[error("client `{client_key}` has neither a label nor a project; give at least one")]
    ClientWithoutLabelOrProject { client_key: String },
    #[error(
        "line `{line_key}` ships by `{shipping}`, which is unknown; allowed values are rocket, train"
    )]
    UnknownShipping { line_key: String, shipping: String },
    #[error(
        "line `{line_key}` ships by train and is fed by line `{feeder_line_key}`; a line shipping by train is drawn as a column and cannot be fed"
    )]
    TrainLineIsFed {
        line_key: String,
        feeder_line_key: String,
    },
    #[error(
        "line `{line_key}` ships by train and has exits; a line shipping by train is drawn as a column and cannot have exits"
    )]
    TrainLineWithExits { line_key: String },
    #[error("line `{line_key}` flows `{flow}`, which is unknown; allowed values are down, up")]
    UnknownFlow { line_key: String, flow: String },
    #[error(
        "line `{line_key}` says which way it flows but does not ship by train; only a line shipping by train is a column"
    )]
    FlowsWithoutTrain { line_key: String },
    #[error(
        "line `{line_key}` names a group but does not ship by train; a group frames columns, and only a line shipping by train is a column"
    )]
    GroupWithoutTrain { line_key: String },
    #[error(
        "the configuration has no factory; list at least one, for example factories: [{{ name: Main, zone: A1 }}]"
    )]
    NoFactories,
    #[error(
        "the factory in the zone `{zone_name}` has no name; give it one, for example name: Main"
    )]
    FactoryWithoutName { zone_name: String },
    #[error(
        "two factories have the same name, `{first_factory_name}` and `{second_factory_name}`; capitals and the spaces around a name do not tell factories apart: rename one"
    )]
    DuplicateFactoryName {
        first_factory_name: String,
        second_factory_name: String,
    },
    #[error(
        "factory `{factory_name}` has the zone `{zone_name}`, which is not a zone; write the letters of a column, then the number of a row, at least 1, for example B2"
    )]
    InvalidZone {
        factory_name: String,
        zone_name: String,
    },
    #[error(
        "factories `{first_factory_name}` and `{second_factory_name}` are both in the zone `{zone}`; give one of them another zone"
    )]
    SharedZone {
        zone: Zone,
        first_factory_name: String,
        second_factory_name: String,
    },
    #[error(
        "line `{line_key}` names no factory; add the one it stands in, for example factory: Main"
    )]
    LineWithoutFactory { line_key: String },
    #[error(
        "line `{line_key}` is in the factory `{factory_name}`, which the `factories` section does not list; add it there, or write the name of a listed one exactly"
    )]
    LineInUnknownFactory {
        line_key: String,
        factory_name: String,
    },
    #[error(
        "factory `{factory_name}` has no line, so nothing would be drawn of it; put a line in it, or remove it"
    )]
    FactoryWithoutLine { factory_name: String },
    #[error(
        "line `{line_key}` of factory `{factory_name}` feeds line `{target_line_key}` of factory `{target_factory_name}`; a line feeds only a line of its own factory: put both in the same one"
    )]
    FeedsAnotherFactory {
        line_key: String,
        factory_name: String,
        target_line_key: String,
        target_factory_name: String,
    },
    #[error(
        "in factory `{factory_name}`, line `{train_line_key}` ships by train and line `{line_key_without_train}` does not; the floor cannot yet draw both in one factory: put them in two"
    )]
    FactoryMixesShipping {
        factory_name: String,
        train_line_key: String,
        line_key_without_train: String,
    },
    #[error(
        "in factory `{factory_name}`, lines `{first_line_key}` and `{second_line_key}` flow opposite ways; the floor cannot yet draw both in one factory: give them the same `flows`, or put them in two"
    )]
    FactoryMixesFlows {
        factory_name: String,
        first_line_key: String,
        second_line_key: String,
    },
    #[error(
        "the ore is in the factory `{factory_name}`, which the `factories` section does not list; write the name of a listed one exactly"
    )]
    OreInUnknownFactory { factory_name: String },
    #[error(
        "the ore is in the factory `{factory_name}`, whose lines ship by train; the floor cannot yet draw ore there: name a factory whose lines do not ship by train"
    )]
    OreInTrainFactory { factory_name: String },
}
