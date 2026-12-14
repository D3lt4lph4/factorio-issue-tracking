use serde::Serialize;
use ts_rs::TS;

/// How the open work items on no line are grouped into ore patches: by the label they carry starting with `prefix`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct OreSource {
    /// For example `cat::`: an item labelled `cat::support` is in the patch `support`.
    pub prefix: String,
}
