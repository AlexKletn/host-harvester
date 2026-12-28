use std::{
    collections::HashSet,
    fs, io,
    path::{Component, Path},
};

use hharvester_values::validate_key;
use serde::Deserialize;

use crate::{BlockImage, Source};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub sources: Vec<Source>,
}

impl Profile {
    pub fn load(path: &Path) -> io::Result<Self> {
        let profile: Self = toml::from_str(&fs::read_to_string(path)?)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        profile.validate()?;
        Ok(profile)
    }

    fn validate(&self) -> io::Result<()> {
        let mut keys = HashSet::new();
        for source in &self.sources {
            if !source.path.is_absolute() {
                return Err(invalid("each source needs an absolute path"));
            }
            if let Some(image) = &source.block_image {
                if source.filesystem.is_some()
                    || source.logical_partition.is_some()
                    || !source.entries.is_empty()
                    || !(1..=BlockImage::MAX_BYTES).contains(&image.bytes)
                {
                    return Err(invalid(
                        "block image must be bounded and cannot have a filesystem or entries",
                    ));
                }
                validate_key(&image.key)?;
                if !keys.insert(&image.key) {
                    return Err(invalid(format!("duplicate key: {}", image.key)));
                }
                continue;
            }
            if source.entries.is_empty() {
                return Err(invalid("each filesystem source needs at least one entry"));
            }
            if let Some(logical) = &source.logical_partition {
                if source.filesystem.as_deref().is_none_or(str::is_empty) {
                    return Err(invalid("logical partition requires a filesystem"));
                }
                if !logical
                    .name
                    .as_bytes()
                    .first()
                    .is_some_and(u8::is_ascii_alphanumeric)
                    || !logical
                        .name
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"_-.".contains(&b))
                {
                    return Err(invalid("invalid logical partition name"));
                }
            }
            for entry in &source.entries {
                validate_key(&entry.key)?;
                if entry.directory {
                    validate_key(&format!("{}.1023", entry.key))?;
                }
                if entry.directory && !matches!(entry.kind, hharvester_values::ValueKind::File) {
                    return Err(invalid("directory entries require kind=file"));
                }
                if !keys.insert(&entry.key) {
                    return Err(invalid(format!("duplicate key: {}", entry.key)));
                }
                let mut parts = entry.path.components();
                if !matches!(parts.next(), Some(Component::Normal(_)))
                    || parts.any(|part| !matches!(part, Component::Normal(_)))
                {
                    return Err(invalid(format!("invalid relative path for {}", entry.key)));
                }
            }
        }
        if keys.is_empty() {
            return Err(invalid("profile has no entries"));
        }
        Ok(())
    }
}

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message.into())
}
