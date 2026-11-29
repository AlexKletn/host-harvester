use std::io;

pub(super) enum ExtentTarget<'a> {
    Linear { device: &'a str, offset: u64 },
    Zero,
}

pub(super) struct Extent<'a> {
    pub start: u64,
    pub sectors: u64,
    pub target: ExtentTarget<'a>,
}

pub(super) struct Layout<'a> {
    pub metadata_device: &'a str,
    pub extents: Vec<Extent<'a>>,
}

impl<'a> Layout<'a> {
    pub fn parse(dump: &'a str, name: &str) -> io::Result<Self> {
        let (_, dump) = dump
            .split_once("Partition table:\n")
            .ok_or_else(invalid_layout)?;
        let (partitions, tables) = dump
            .split_once("Super partition layout:\n")
            .ok_or_else(invalid_layout)?;
        let partition = partitions
            .split("------------------------")
            .find(|entry| field(entry, "Name: ") == Some(name))
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, format!("{name} is absent")))?;
        let attributes = field(partition, "Attributes: ").ok_or_else(invalid_layout)?;
        if attributes
            .split(|c: char| c == ',' || c.is_ascii_whitespace())
            .any(|value| matches!(value, "updated" | "disabled"))
        {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                format!("{name} is disabled or needs a snapshot mapping"),
            ));
        }
        let (_, extent_rows) = partition
            .split_once("Extents:")
            .ok_or_else(invalid_layout)?;
        let extents = parse_extents(extent_rows)?;
        let (_, devices) = tables
            .split_once("Block device table:\n")
            .ok_or_else(invalid_layout)?;
        let (devices, _) = devices
            .split_once("Group table:\n")
            .ok_or_else(invalid_layout)?;
        let metadata_device = field(devices, "Partition name: ").ok_or_else(invalid_layout)?;
        Ok(Self {
            metadata_device,
            extents,
        })
    }
}

fn field<'a>(section: &'a str, prefix: &str) -> Option<&'a str> {
    section
        .lines()
        .find_map(|line| line.trim().strip_prefix(prefix))
}

fn parse_extents(rows: &str) -> io::Result<Vec<Extent<'_>>> {
    let mut next_sector = 0;
    let mut extents = Vec::new();
    for row in rows.lines().filter(|line| !line.trim().is_empty()) {
        let fields: Vec<_> = row.split_ascii_whitespace().collect();
        let (start, last, target) = match fields.as_slice() {
            [start, "..", last, "linear", device, offset] => (
                *start,
                *last,
                ExtentTarget::Linear {
                    device,
                    offset: sector(offset)?,
                },
            ),
            [start, "..", last, "zero"] => (*start, *last, ExtentTarget::Zero),
            _ => return Err(invalid_layout()),
        };
        let start = sector(start)?;
        let end = sector(last)?.checked_add(1).ok_or_else(invalid_layout)?;
        if start != next_sector || end <= start {
            return Err(invalid_layout());
        }
        extents.push(Extent {
            start,
            sectors: end - start,
            target,
        });
        next_sector = end;
    }
    if extents.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "logical partition is empty",
        ));
    }
    Ok(extents)
}

fn sector(value: &str) -> io::Result<u64> {
    value.parse().map_err(|_| invalid_layout())
}

fn invalid_layout() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "invalid lpdump partition layout",
    )
}

#[cfg(test)]
#[path = "lp_layout.tests.rs"]
mod tests;
