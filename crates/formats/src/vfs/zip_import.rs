use super::archive::ZipArchive;
use super::zip::{read_zip_member, zip_entries_with_max_entries, ZipEntry, ZipProgress};
use super::{join, Vfs};
use std::sync::Arc;

pub const MAX_ZIP_TOTAL_BYTES: u64 = 1 << 30;
pub const MAX_ZIP_ENTRIES: usize = 10_000;

pub(super) fn check_zip_limits(entries: &[ZipEntry], max_total_bytes: u64, max_entries: usize) -> Result<(), String> {
    if entries.len() > max_entries {
        return Err(format!("zip: too many entries: {} exceeds limit of {max_entries}", entries.len()));
    }
    let declared_total = entries.iter().fold(0u64, |acc, e| acc.saturating_add(e.usize));
    if declared_total > max_total_bytes {
        return Err(total_limit_exceeded(max_total_bytes));
    }
    Ok(())
}

pub(super) fn total_limit_exceeded(max_total_bytes: u64) -> String {
    format!("zip: archive too large: total decompressed size exceeds limit of {max_total_bytes} bytes")
}

pub fn add_zip(vfs: &mut Vfs, bytes: &[u8], prefix: &str) -> Result<usize, String> {
    add_zip_with_progress(vfs, bytes, prefix, None)
}

pub fn add_zip_with_progress(vfs: &mut Vfs, bytes: &[u8], prefix: &str, progress: Option<&ZipProgress>) -> Result<usize, String> {
    add_zip_with_limits(vfs, bytes, prefix, progress, MAX_ZIP_TOTAL_BYTES, MAX_ZIP_ENTRIES)
}

pub fn add_zip_with_limits(vfs: &mut Vfs, bytes: &[u8], prefix: &str, progress: Option<&ZipProgress>, max_total_bytes: u64, max_entries: usize) -> Result<usize, String> {
    use std::sync::atomic::Ordering::Relaxed;
    let archive = Arc::new(bytes.to_vec());
    let entries = zip_entries_with_max_entries(|at, len| {
        let start = usize::try_from(at).ok()?;
        Some(archive.get(start..start.checked_add(len)?)?.to_vec())
    }, archive.len() as u64, max_entries)?;
    check_zip_limits(&entries, max_total_bytes, max_entries)?;
    if let Some(p) = progress {
        p.total.store(entries.len(), Relaxed);
    }
    let source = ZipArchive::Bytes(archive);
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
            *p.current_name.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = e.name.clone();
            p.done.fetch_add(1, Relaxed);
        }
        vfs.insert(join(prefix, &e.name), data);
        added += 1;
    }
    Ok(added)
}
