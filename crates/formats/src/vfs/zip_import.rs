use super::archive::{Blob, ByteStore, ZipArchive};
use super::zip::{
    index_entries, read_zip_member, zip_entries_with_max_entries, ZipEntry, ZipProgress,
};
use super::{join, Vfs};

pub const MAX_ZIP_TOTAL_BYTES: u64 = 1 << 30;
pub const MAX_ZIP_ENTRIES: usize = 10_000;

pub(super) fn check_zip_limits(
    entries: &[ZipEntry],
    max_total_bytes: u64,
    max_entries: usize,
) -> Result<(), String> {
    if entries.len() > max_entries {
        return Err(format!(
            "zip: too many entries: {} exceeds limit of {max_entries}",
            entries.len()
        ));
    }
    let declared_total = entries
        .iter()
        .fold(0u64, |acc, e| acc.saturating_add(e.usize));
    if declared_total > max_total_bytes {
        return Err(total_limit_exceeded(max_total_bytes));
    }
    Ok(())
}

pub(super) fn total_limit_exceeded(max_total_bytes: u64) -> String {
    format!(
        "zip: archive too large: total decompressed size exceeds limit of {max_total_bytes} bytes"
    )
}

pub fn index_zip(vfs: &mut Vfs, archive: Blob, prefix: &str) -> Result<usize, String> {
    let entries = zip_entries_with_max_entries(
        |at, len| archive.read(at, len),
        archive.len(),
        MAX_ZIP_ENTRIES,
    )?;
    check_zip_limits(&entries, MAX_ZIP_TOTAL_BYTES, MAX_ZIP_ENTRIES)?;
    Ok(index_entries(
        vfs,
        ZipArchive::Stored(archive),
        &entries,
        prefix,
    ))
}

pub fn add_zip(vfs: &mut Vfs, bytes: &[u8], prefix: &str) -> Result<usize, String> {
    add_zip_with_progress(vfs, bytes, prefix, None)
}

pub fn add_zip_with_progress(
    vfs: &mut Vfs,
    bytes: &[u8],
    prefix: &str,
    progress: Option<&ZipProgress>,
) -> Result<usize, String> {
    add_zip_with_limits(
        vfs,
        bytes,
        prefix,
        progress,
        MAX_ZIP_TOTAL_BYTES,
        MAX_ZIP_ENTRIES,
    )
}

pub fn add_zip_with_limits(
    vfs: &mut Vfs,
    bytes: &[u8],
    prefix: &str,
    progress: Option<&ZipProgress>,
    max_total_bytes: u64,
    max_entries: usize,
) -> Result<usize, String> {
    use std::sync::atomic::Ordering::Relaxed;
    let archive = Blob::from(bytes.to_vec());
    let entries =
        zip_entries_with_max_entries(|at, len| archive.read(at, len), archive.len(), max_entries)?;
    check_zip_limits(&entries, max_total_bytes, max_entries)?;
    if let Some(p) = progress {
        p.total.store(entries.len(), Relaxed);
    }
    let source = ZipArchive::Stored(archive);
    let mut added = 0;
    let mut total_read = 0u64;
    for e in &entries {
        let data = read_zip_member(&source, e.method, e.csize, e.usize, e.local)
            .ok_or_else(|| format!("zip: {}: could not read entry", e.name))?;
        total_read = total_read.saturating_add(data.len() as u64);
        if total_read > max_total_bytes {
            return Err(total_limit_exceeded(max_total_bytes));
        }
        if let Some(p) = progress {
            *p.current_name
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()) = e.name.clone();
            p.done.fetch_add(1, Relaxed);
        }
        vfs.insert(join(prefix, &e.name), data);
        added += 1;
    }
    Ok(added)
}

#[cfg(test)]
mod tests {
    use super::super::{char_key, find_char_defs, find_stage_defs, stage_key};
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    use std::sync::Arc;

    const PACK: &[u8] = include_bytes!("../../../../assets/mugen/elecbyte.zip");

    struct Metered(Vec<u8>, Arc<AtomicU64>);

    impl ByteStore for Metered {
        fn len(&self) -> u64 {
            self.0.len() as u64
        }
        fn read(&self, at: u64, len: usize) -> Option<Vec<u8>> {
            self.1.fetch_add(len as u64, Relaxed);
            self.0.read(at, len)
        }
    }

    #[test]
    fn an_indexed_pack_is_the_same_fighter_as_an_unpacked_one() {
        let (mut unpacked, mut indexed) = (Vfs::new(), Vfs::new());
        let count = add_zip(&mut unpacked, PACK, "").unwrap();
        assert_eq!(
            index_zip(&mut indexed, PACK.to_vec().into(), "").unwrap(),
            count
        );
        assert!(indexed.keys().eq(unpacked.keys()));
        assert!(indexed.keys().all(
            |key| indexed.get(key).unwrap().as_slice() == unpacked.get(key).unwrap().as_slice()
        ));
        let (chars, stages) = (find_char_defs(&indexed), find_stage_defs(&indexed));
        assert!(!chars.is_empty() && !stages.is_empty());
        assert!(
            chars
                .iter()
                .all(|def| char_key(&indexed, def) == char_key(&unpacked, def)),
            "favorites and records are saved under this key"
        );
        assert!(stages
            .iter()
            .all(|def| stage_key(&indexed, def) == stage_key(&unpacked, def)));
    }

    #[test]
    fn indexing_a_pack_reads_its_directory_and_leaves_the_files_in_the_store() {
        let read = Arc::new(AtomicU64::new(0));
        let mut vfs = Vfs::new();
        index_zip(
            &mut vfs,
            Blob::new(Arc::new(Metered(PACK.to_vec(), read.clone()))),
            "",
        )
        .unwrap();
        assert!(
            read.load(Relaxed) < PACK.len() as u64 / 10,
            "read {} of {} bytes",
            read.load(Relaxed),
            PACK.len()
        );
        let handle = vfs.handle(&find_char_defs(&vfs)[0]).unwrap();
        drop(vfs);
        assert_eq!(handle.bytes().unwrap().len() as u64, handle.size());
    }
    #[test]
    fn the_head_of_a_big_file_does_not_unpack_the_whole_file() {
        let read = Arc::new(AtomicU64::new(0));
        let mut vfs = Vfs::new();
        index_zip(
            &mut vfs,
            Blob::new(Arc::new(Metered(PACK.to_vec(), read.clone()))),
            "",
        )
        .unwrap();
        let sprites = "chars/kfm720/kfm720.sff";
        read.store(0, Relaxed);
        let head = vfs.get_prefix(sprites, 4 << 10).unwrap();
        assert!(
            read.load(Relaxed) <= (4 << 10) + 30,
            "read {} bytes",
            read.load(Relaxed)
        );
        let whole = vfs.get(sprites).unwrap();
        assert_eq!(head, whole[..4 << 10]);
        assert_eq!(
            vfs.get_prefix(sprites, usize::MAX >> 1).unwrap().len(),
            whole.len(),
            "a file shorter than the head comes whole"
        );
    }
}
