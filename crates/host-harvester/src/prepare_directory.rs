use std::{
    fs::{self, File},
    io::{self, Read},
    path::Path,
};

use hharvester_storage::StorageReader;
use host_harvester::prepare_firmware;

pub fn prepare(reader: &impl StorageReader, key: &str, destination: &Path) -> io::Result<()> {
    let mut index = String::new();
    let descriptor = reader.file_descriptor(key)?;
    File::from(descriptor)
        .take(262_145)
        .read_to_string(&mut index)?;
    if index.len() > 262_144 {
        return Err(io::Error::other("directory index too large"));
    }
    fs::create_dir(destination)?;
    let result = index.lines().enumerate().try_for_each(|(i, name)| {
        if matches!(name, "" | "." | "..")
            || !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
        {
            return Err(io::Error::other("invalid index entry"));
        }
        prepare_firmware(reader, &format!("{key}.{i}"), &destination.join(name))
    });
    if result.is_err() {
        let _ = fs::remove_dir_all(destination);
    }
    result
}
