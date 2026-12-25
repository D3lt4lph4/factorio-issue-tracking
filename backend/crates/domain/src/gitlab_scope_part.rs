/// One thing the GitLab scope names, by its full path; the sync remembers for each how far it was read.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GitlabScopePart {
    /// Read with its subgroups.
    Group {
        path: String,
    },
    Project {
        path: String,
    },
}
