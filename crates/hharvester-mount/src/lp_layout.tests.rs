use super::*;

fn dump(attributes: &str, extents: &str) -> String {
    format!(
        "Slot 1:\nPartition table:\n------------------------\n\
         Name: vendor_a\nAttributes: {attributes}\nExtents:\n{extents}\n\
         ------------------------\nSuper partition layout:\n\
         Block device table:\nPartition name: super\nGroup table:\n"
    )
}

#[test]
fn reads_linear_and_zero_extents_in_logical_order() -> io::Result<()> {
    let dump = dump(
        "readonly",
        "0 .. 7 linear super 2048\n8 .. 9 zero\n10 .. 17 linear vendor 32",
    );
    let layout = Layout::parse(&dump, "vendor_a")?;
    assert_eq!(layout.metadata_device, "super");
    assert_eq!(layout.extents.len(), 3);
    assert_eq!(layout.extents[0].sectors, 8);
    assert!(matches!(
        layout.extents[0].target,
        ExtentTarget::Linear {
            device: "super",
            offset: 2048
        }
    ));
    assert!(matches!(layout.extents[1].target, ExtentTarget::Zero));
    assert_eq!(layout.extents[2].start, 10);
    Ok(())
}

#[test]
fn rejects_empty_broken_or_snapshot_partitions() {
    for (attributes, extents, expected) in [
        ("none", "", io::ErrorKind::NotFound),
        (
            "none",
            "0 .. 7 zero\n9 .. 15 zero",
            io::ErrorKind::InvalidData,
        ),
        (
            "none",
            "0 .. 18446744073709551615 zero",
            io::ErrorKind::InvalidData,
        ),
        (
            "readonly,updated",
            "0 .. 7 zero",
            io::ErrorKind::Unsupported,
        ),
        ("disabled", "0 .. 7 zero", io::ErrorKind::Unsupported),
    ] {
        let input = dump(attributes, extents);
        assert!(
            matches!(Layout::parse(&input, "vendor_a"), Err(error) if error.kind() == expected)
        );
    }
}
