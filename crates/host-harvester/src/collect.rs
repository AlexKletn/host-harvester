use std::{io, path::Path};

use hharvester_mount::{LogicalDisk, MountedDisk, open_file_beneath};
use hharvester_profile::{Profile, Source};
use hharvester_storage_files::{FileStore, Import};

#[path = "collect_block_image.rs"]
mod collect_block_image;
#[path = "collect_directory.rs"]
mod collect_directory;

pub fn collect(profile_path: &Path, store: &FileStore, work_dir: &Path) -> io::Result<bool> {
    let Some(mut import) = store.begin_import()? else {
        return Ok(false);
    };

    let profile = Profile::load(profile_path)?;
    for source in profile.sources {
        collect_source(&mut import, &source, work_dir).map_err(|error| at(&source.path, error))?;
    }

    import.commit()?;
    Ok(true)
}

fn collect_source(import: &mut Import, source: &Source, work_dir: &Path) -> io::Result<()> {
    if let Some(image) = &source.block_image {
        return collect_block_image::collect(import, &source.path, image);
    }
    let Some(filesystem) = &source.filesystem else {
        return collect_entries(import, &source.path, &source.entries);
    };
    if let Some(partition) = &source.logical_partition {
        let mut logical = LogicalDisk::open(&source.path, &partition.name, partition.slot)?;
        let collected = collect_disk(import, source, work_dir, logical.path(), filesystem);
        let closed = logical.close();
        return collected.and(closed);
    }
    collect_disk(import, source, work_dir, &source.path, filesystem)
}

fn collect_disk(
    import: &mut Import,
    source: &Source,
    work_dir: &Path,
    device: &Path,
    filesystem: &str,
) -> io::Result<()> {
    let mut disk = MountedDisk::mount_with_filesystem(work_dir, device, filesystem)?;
    let collected = collect_entries(import, disk.mount_point(), &source.entries);
    let unmounted = disk.unmount();
    collected.and(unmounted)
}

fn collect_entries(
    import: &mut Import,
    root: &Path,
    entries: &[hharvester_profile::Entry],
) -> io::Result<()> {
    for entry in entries {
        if entry.directory {
            collect_directory::collect(import, root, entry)
                .map_err(|error| at(&root.join(&entry.path), error))?;
            continue;
        }
        let file = open_file_beneath(root, &entry.path)
            .map_err(|error| at(&root.join(&entry.path), error))?;
        import
            .put(&entry.key, entry.kind, file)
            .map_err(|error| io::Error::new(error.kind(), format!("{}: {error}", entry.key)))?;
    }
    Ok(())
}

fn at(path: &Path, error: io::Error) -> io::Error {
    io::Error::new(error.kind(), format!("{}: {error}", path.display()))
}
