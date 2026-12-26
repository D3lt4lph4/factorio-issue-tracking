use factory_domain::label::Label;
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
        "label `{label}` is used twice: by {first_use} and by {second_use}; a label puts a work item in one place of its line: give one of them another label"
    )]
    DuplicateLabel {
        label: Label,
        first_use: String,
        second_use: String,
    },
    #[error(
        "step `{step_name}` of line `{line_key}` has place_count = {place_count}; place_count must be at least 1"
    )]
    PlaceCountBelowOne {
        line_key: String,
        step_name: String,
        place_count: u32,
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
        "the storage of line `{line_key}` has no label; write the GitLab label that puts a work item in it"
    )]
    StorageWithoutLabel { line_key: String },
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
        "features source `label_prefix` requires a `label_prefix`, for example label_prefix: \"feature::\""
    )]
    FeatureSourceWithoutLabelPrefix,
    #[error(
        "gitlab {section}: `{path}` is not a full path; use names separated by single slashes, for example example-group/sub-group"
    )]
    InvalidGitlabPath { section: &'static str, path: String },
    #[error("gitlab {section}: `{path}` is listed twice")]
    DuplicateGitlabPath { section: &'static str, path: String },
    #[error(
        "line `{line_key}` has no main label; write the GitLab label that puts a work item on this line, for example main_label: \"cat::development\""
    )]
    LineWithoutMainLabel { line_key: String },
    #[error(
        "lines `{earlier_line_key}` and `{later_line_key}` both have the main label `{main_label}` and no `only`, so a work item could be on either; restrict one of them with `only`, or give it another main label"
    )]
    TwoUnrestrictedLinesOfMainLabel {
        main_label: Label,
        earlier_line_key: String,
        later_line_key: String,
    },
    #[error(
        "lines `{earlier_line_key}` and `{later_line_key}` both have the main label `{main_label}`, and what they are `only` for can be the same work item; let them name different clients, or write by_email: true on one and by_email: false on the other"
    )]
    OverlappingRestrictionsOfMainLabel {
        main_label: Label,
        earlier_line_key: String,
        later_line_key: String,
    },
    #[error(
        "main_label_priority lists `{main_label}`, which is the main label of no line; write the main label of a line exactly, or remove it from the list"
    )]
    UnknownMainLabelInPriority { main_label: Label },
    #[error("main_label_priority lists `{main_label}` twice; keep it once")]
    DuplicateMainLabelInPriority { main_label: Label },
    #[error(
        "line `{line_key}` is only for the client `{client_key}`, which the `clients` section does not list"
    )]
    UnknownClient {
        line_key: String,
        client_key: String,
    },
    #[error(
        "line `{line_key}` has an `only` that restricts nothing; name a client or by_email in it, or leave it out"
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
        "line `{line_key}` ships by train but feeds line `{target_line_key}`; the floor draws a platform only at the end of a line, which is a limit of the drawing: leave `ships_by` out, or let the line end"
    )]
    FeedingLineShipsByTrain {
        line_key: String,
        target_line_key: String,
    },
    #[error(
        "line `{line_key}` ships by rocket but feeds line `{target_line_key}`; only a line that ends chooses its vehicle, so this would change nothing: leave `ships_by` out, or let the line end"
    )]
    FeedingLineShipsByRocket {
        line_key: String,
        target_line_key: String,
    },
    #[error(
        "line `{line_key}` says `flows: {flow}`, but a factory says which way all its lines run: write `flows: {flow}` on its factory, beside the name and the zone, and leave it out of the line"
    )]
    FlowsOnLine { line_key: String, flow: String },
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
        "factory `{factory_name}` flows `{flow}`, which is unknown; allowed values are right, down, up"
    )]
    UnknownFlow { factory_name: String, flow: String },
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
        "line `{line_key}` ships by train but its factory `{factory_name}` is a factory of rows, where no train stops at the end of a line; it is a limit of the drawing: write `flows: down` (or `up`) on the factory, or let the line ship by rocket"
    )]
    TrainLineInFactoryOfRows {
        line_key: String,
        factory_name: String,
    },
    #[error(
        "line `{line_key}` names a group but its factory `{factory_name}` is a factory of rows; a group frames columns, which is a limit of the drawing: leave the group out, or write `flows: down` (or `up`) on the factory"
    )]
    GroupInFactoryOfRows {
        line_key: String,
        factory_name: String,
    },
    #[error(
        "line `{feeder_line_key}` feeds line `{line_key}` in the factory `{factory_name}`, a factory of columns; no line can join a column, which is a limit of the drawing: let `{feeder_line_key}` end, or put both in a factory of rows"
    )]
    ColumnIsFed {
        line_key: String,
        factory_name: String,
        feeder_line_key: String,
    },
    #[error(
        "the ore is in the factory `{factory_name}`, which the `factories` section does not list; write the name of a listed one exactly"
    )]
    OreInUnknownFactory { factory_name: String },
    #[error(
        "the ore is in the factory `{factory_name}`, a factory of columns; the ore is drawn left of rows only, which is a limit of the drawing: name a factory of rows"
    )]
    OreInFactoryOfColumns { factory_name: String },
}
