use std::{
    fs::File,
    io::{self, Read},
    os::unix::fs::FileTypeExt,
    path::Path,
};

use hharvester_profile::BlockImage;
use hharvester_storage_files::Import;
use hharvester_values::ValueKind;

pub(super) fn collect(import: &mut Import, path: &Path, image: &BlockImage) -> io::Result<()> {
    let mut device = File::open(path)?;
    if !device.metadata()?.file_type().is_block_device() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected a block device",
        ));
    }
    let mut bytes = vec![0; image.bytes];
    device.read_exact(&mut bytes)?;
    import.put(&image.key, ValueKind::File, bytes.as_slice())
}
