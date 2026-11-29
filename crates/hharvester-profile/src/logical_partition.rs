use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LogicalPartition {
    pub name: String,
    pub slot: u32,
}
