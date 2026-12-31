use ume_formats::vfs::{add_zip, add_zip_with_limits, Vfs};

fn zip_with_entries(entries: &[(&str, u16, u32, &[u8])]) -> Vec<u8> {
    let mut z = Vec::new();
    let mut central = Vec::new();
    for (name, method, declared_size, data) in entries {
        let name = name.as_bytes();
        let local = z.len() as u32;
        z.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        z.extend_from_slice(&[20, 0, 0, 0]);
        z.extend_from_slice(&method.to_le_bytes());
        z.extend_from_slice(&[0, 0, 0, 0]);
        z.extend_from_slice(&0u32.to_le_bytes());
        z.extend_from_slice(&(data.len() as u32).to_le_bytes());
        z.extend_from_slice(&declared_size.to_le_bytes());
        z.extend_from_slice(&(name.len() as u16).to_le_bytes());
        z.extend_from_slice(&0u16.to_le_bytes());
        z.extend_from_slice(name);
        z.extend_from_slice(data);
        central.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        central.extend_from_slice(&[20, 0, 20, 0, 0, 0]);
        central.extend_from_slice(&method.to_le_bytes());
        central.extend_from_slice(&[0, 0, 0, 0]);
        central.extend_from_slice(&0u32.to_le_bytes());
        central.extend_from_slice(&(data.len() as u32).to_le_bytes());
        central.extend_from_slice(&declared_size.to_le_bytes());
        central.extend_from_slice(&(name.len() as u16).to_le_bytes());
        central.extend_from_slice(&[0; 12]);
        central.extend_from_slice(&local.to_le_bytes());
        central.extend_from_slice(name);
    }
    let cd_start = z.len() as u32;
    let cd_size = central.len() as u32;
    z.extend_from_slice(&central);
    z.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    z.extend_from_slice(&[0; 4]);
    z.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    z.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    z.extend_from_slice(&cd_size.to_le_bytes());
    z.extend_from_slice(&cd_start.to_le_bytes());
    z.extend_from_slice(&0u16.to_le_bytes());
    z
}

fn stored_zip_with_deflate(declared_size: u32, deflated: &[u8]) -> Vec<u8> {
    zip_with_entries(&[("a.bin", 8, declared_size, deflated)])
}

#[test]
fn rejects_entry_inflating_past_limit() {
    let payload = vec![0u8; 300 << 20];
    let deflated = miniz_oxide::deflate::compress_to_vec(&payload, 1);
    drop(payload);
    let zip = stored_zip_with_deflate(u32::MAX, &deflated);
    let mut v = Vfs::new();
    assert!(add_zip(&mut v, &zip, "").is_err());
}

#[test]
fn accepts_small_deflated_entry() {
    let deflated = miniz_oxide::deflate::compress_to_vec(b"hello", 1);
    let zip = stored_zip_with_deflate(5, &deflated);
    let mut v = Vfs::new();
    assert_eq!(add_zip(&mut v, &zip, "").unwrap(), 1);
}

#[test]
fn accepts_deflate_with_exaggerated_size_hint() {
    let deflated = miniz_oxide::deflate::compress_to_vec(b"hello", 1);
    let zip = stored_zip_with_deflate(256 << 20, &deflated);
    let mut v = Vfs::new();
    assert_eq!(add_zip(&mut v, &zip, "").unwrap(), 1);
    assert_eq!(v.values().next().unwrap(), b"hello");
}

#[test]
fn rejects_oversized_stored_entry_before_reading_data() {
    let mut zip = stored_zip_with_deflate(1, b"x");
    let central = zip
        .windows(4)
        .position(|s| s == 0x0201_4b50u32.to_le_bytes())
        .unwrap();
    zip[central + 10..central + 12].copy_from_slice(&0u16.to_le_bytes());
    zip[central + 20..central + 24].copy_from_slice(&(257u32 << 20).to_le_bytes());
    let mut v = Vfs::new();
    assert!(add_zip(&mut v, &zip, "")
        .unwrap_err()
        .contains("entry too large"));
}

#[test]
fn accepts_normal_multi_entry_zip() {
    let zip = zip_with_entries(&[
        ("a.txt", 0, 5, b"hello"),
        ("b.txt", 0, 5, b"world"),
        ("sub/c.txt", 0, 1, b"!"),
    ]);
    let mut v = Vfs::new();
    assert_eq!(add_zip(&mut v, &zip, "").unwrap(), 3);
    assert_eq!(v.get("a.txt").unwrap().as_slice(), b"hello");
    assert_eq!(v.get("b.txt").unwrap().as_slice(), b"world");
    assert_eq!(v.get("sub/c.txt").unwrap().as_slice(), b"!");
}

#[test]
fn accepts_multi_entry_zip_at_exact_limits() {
    let zip = zip_with_entries(&[("a.txt", 0, 5, b"hello"), ("b.txt", 0, 5, b"world")]);
    let mut v = Vfs::new();
    assert_eq!(
        add_zip_with_limits(&mut v, &zip, "", None, 10, 2).unwrap(),
        2
    );
}

#[test]
fn rejects_declared_total_past_limit_before_inserting() {
    let deflated = miniz_oxide::deflate::compress_to_vec(b"hello", 1);
    let zip = zip_with_entries(&[
        ("a.bin", 8, 512, &deflated),
        ("b.bin", 8, 512, &deflated),
        ("c.bin", 8, 512, &deflated),
    ]);
    assert!(zip.len() < 4096);
    let mut v = Vfs::new();
    let err = add_zip_with_limits(&mut v, &zip, "", None, 1024, 100).unwrap_err();
    assert!(
        err.contains("total decompressed size exceeds limit"),
        "{err}"
    );
    assert!(v.is_empty());
}

#[test]
fn rejects_actual_total_past_limit_while_reading() {
    let payload = vec![b'a'; 600];
    let deflated = miniz_oxide::deflate::compress_to_vec(&payload, 1);
    let zip = zip_with_entries(&[("a.bin", 8, 1, &deflated), ("b.bin", 8, 1, &deflated)]);
    let mut v = Vfs::new();
    let err = add_zip_with_limits(&mut v, &zip, "", None, 1024, 100).unwrap_err();
    assert!(
        err.contains("total decompressed size exceeds limit"),
        "{err}"
    );
    assert_eq!(v.len(), 1);
    assert_eq!(v.get("a.bin").unwrap().len(), 600);
}

#[test]
fn rejects_too_many_entries() {
    let zip = zip_with_entries(&[
        ("a.txt", 0, 1, b"a"),
        ("b.txt", 0, 1, b"b"),
        ("c.txt", 0, 1, b"c"),
    ]);
    let mut v = Vfs::new();
    let err = add_zip_with_limits(&mut v, &zip, "", None, 1 << 30, 2).unwrap_err();
    assert!(err.contains("too many entries"), "{err}");
    assert!(v.is_empty());
}
