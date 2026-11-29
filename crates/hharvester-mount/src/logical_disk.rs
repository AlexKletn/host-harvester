use std::{
    fmt::Write,
    fs, io,
    os::unix::fs::{FileTypeExt, MetadataExt},
    path::{Component, Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};

use nix::sys::stat::{major, minor};

use super::{
    command::run,
    lp_layout::{ExtentTarget, Layout},
};

static NEXT_MAPPING: AtomicU64 = AtomicU64::new(0);

pub struct LogicalDisk {
    name: String,
    path: PathBuf,
    mapped: bool,
}

impl LogicalDisk {
    pub fn open(super_device: &Path, name: &str, slot: u32) -> io::Result<Self> {
        block_device_number(super_device)?;
        let dump = run(Command::new("lpdump")
            .env("LC_ALL", "C")
            .args(["--slot", &slot.to_string(), "--"])
            .arg(super_device))?;
        let dump = std::str::from_utf8(&dump.stdout).map_err(io::Error::other)?;
        let layout = Layout::parse(dump, name)?;
        let table = mapping_table(super_device, layout)?;
        let serial = NEXT_MAPPING.fetch_add(1, Ordering::Relaxed);
        let name = format!("host-harvester-{}-{serial}", std::process::id());
        run(Command::new("dmsetup").args([
            "create",
            "--readonly",
            "--noudevsync",
            &name,
            "--table",
            &table,
        ]))?;
        let disk = Self {
            path: Path::new("/dev/mapper").join(&name),
            name,
            mapped: true,
        };
        run(Command::new("dmsetup").args(["mknodes", &disk.name]))?;
        Ok(disk)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn close(&mut self) -> io::Result<()> {
        if self.mapped {
            run(Command::new("dmsetup").args([
                "remove",
                "--deferred",
                "--noudevsync",
                &self.name,
            ]))?;
            self.mapped = false;
        }
        Ok(())
    }
}

impl Drop for LogicalDisk {
    fn drop(&mut self) {
        let _ = self.close();
    }
}

fn mapping_table(super_device: &Path, layout: Layout<'_>) -> io::Result<String> {
    let mut table = String::new();
    for extent in layout.extents {
        let target = match extent.target {
            ExtentTarget::Zero => String::from("zero"),
            ExtentTarget::Linear { device, offset } => {
                let number = if device == layout.metadata_device {
                    block_device_number(super_device)?
                } else {
                    let path = Path::new(device);
                    if !matches!(path.components().next(), Some(Component::Normal(_)))
                        || path.file_name() != Some(path.as_os_str())
                    {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            "invalid LP device name",
                        ));
                    }
                    block_device_number(&Path::new("/dev/disk/by-partlabel").join(path))?
                };
                format!("linear {number} {offset}")
            }
        };
        writeln!(table, "{} {} {target}", extent.start, extent.sectors)
            .map_err(io::Error::other)?;
    }
    Ok(table)
}

fn block_device_number(path: &Path) -> io::Result<String> {
    let metadata = fs::metadata(path)?;
    if !metadata.file_type().is_block_device() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected a block device",
        ));
    }
    Ok(format!(
        "{}:{}",
        major(metadata.rdev()),
        minor(metadata.rdev())
    ))
}
