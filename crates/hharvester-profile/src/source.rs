use std::path::PathBuf;

use serde::Deserialize;

use crate::{BlockImage, Entry, LogicalPartition};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub path: PathBuf,
    pub filesystem: Option<String>,
    pub logical_partition: Option<LogicalPartition>,
    pub block_image: Option<BlockImage>,
    #[serde(default)]
    pub entries: Vec<Entry>,
}
