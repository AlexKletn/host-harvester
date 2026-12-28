use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlockImage {
    pub key: String,
    pub bytes: usize,
}

impl BlockImage {
    pub(crate) const MAX_BYTES: usize = 16 * 1024 * 1024;
}
