use std::path::PathBuf;

use serde::Deserialize;

use crate::{Entry, LogicalPartition};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub path: PathBuf,
    pub filesystem: Option<String>,
    pub logical_partition: Option<LogicalPartition>,
    pub entries: Vec<Entry>,
}
