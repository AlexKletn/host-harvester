#[cfg(target_os = "linux")]
mod command;
#[cfg(target_os = "linux")]
mod logical_disk;
#[cfg(target_os = "linux")]
mod lp_layout;
#[cfg(target_os = "linux")]
mod mounted_disk;

#[cfg(target_os = "linux")]
pub use logical_disk::LogicalDisk;
#[cfg(target_os = "linux")]
pub use mounted_disk::{MountedDisk, open_file_beneath, read_file_beneath};
