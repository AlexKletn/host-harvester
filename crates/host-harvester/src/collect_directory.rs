use std::{
    fs::File,
    io::{self, Read},
    path::Path,
};

use hharvester_profile::Entry;
use hharvester_storage_files::Import;
use hharvester_values::ValueKind;
use nix::{
    dir::{Dir, Type},
    fcntl::{OFlag, OpenHow, ResolveFlag, openat2},
};

const MAX_FILES: usize = 1024;
const MAX_BYTES: u64 = 16 * 1024 * 1024;

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

fn names(dir: &mut Dir) -> io::Result<Vec<String>> {
    let mut files = Vec::new();
    for item in dir.iter() {
        let item = item?;
        if item.file_type() != Some(Type::File) {
            continue;
        }
        let name = item
            .file_name()
            .to_str()
            .map_err(|_| invalid("invalid filename"))?;
        if files.len() == MAX_FILES
            || !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
        {
            return Err(invalid("unsupported directory contents"));
        }
        files.push(name.to_owned());
    }
    files.sort_unstable();
    Ok(files)
}

// Publish the ordered filename index and its files in the same import transaction.
pub(super) fn collect(import: &mut Import, root: &Path, entry: &Entry) -> io::Result<()> {
    let how = OpenHow::new()
        .flags(OFlag::O_RDONLY | OFlag::O_CLOEXEC | OFlag::O_DIRECTORY)
        .resolve(ResolveFlag::RESOLVE_BENEATH | ResolveFlag::RESOLVE_NO_SYMLINKS);
    let fd = openat2(File::open(root)?, &entry.path, how)?;
    let mut dir = Dir::from_fd(fd.try_clone()?)?;
    let files = names(&mut dir)?;
    let mut remaining = MAX_BYTES;
    for (index, name) in files.iter().enumerate() {
        let how = OpenHow::new()
            .flags(OFlag::O_RDONLY | OFlag::O_CLOEXEC | OFlag::O_NONBLOCK)
            .resolve(ResolveFlag::RESOLVE_BENEATH | ResolveFlag::RESOLVE_NO_SYMLINKS);
        let file = File::from(openat2(&fd, name.as_str(), how)?);
        let metadata = file.metadata()?;
        if !metadata.is_file() || metadata.len() > remaining {
            return Err(invalid("invalid or oversized directory entry"));
        }
        let mut bounded = file.take(remaining + 1);
        import.put(
            &format!("{}.{index}", entry.key),
            ValueKind::File,
            &mut bounded,
        )?;
        remaining = bounded
            .limit()
            .checked_sub(1)
            .ok_or_else(|| invalid("directory exceeds size limit"))?;
    }
    import.put(&entry.key, ValueKind::File, files.join("\n").as_bytes())
}
