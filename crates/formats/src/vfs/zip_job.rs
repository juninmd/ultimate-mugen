use super::archive::{Blob, ByteStore, ZipArchive};
use super::zip::{index_entries, read_zip_member, zip_entries, ZipEntry};
use super::zip_import::{
    check_zip_limits, total_limit_exceeded, MAX_ZIP_ENTRIES, MAX_ZIP_TOTAL_BYTES,
};
use super::Vfs;

/// Incremental zip check and indexing: each `step` inflates a bounded amount of data to prove the
/// entries are readable, so a single-threaded host (the browser) can paint a real progress bar
/// between slices. The files stay zipped in the archive and are inflated when something reads them.
pub struct ZipJob {
    source: ZipArchive,
    entries: Vec<ZipEntry>,
    next: usize,
    vfs: Vfs,
    done_bytes: u64,
    read_bytes: u64,
    total_bytes: u64,
}

impl ZipJob {
    pub fn new(archive: Blob) -> Result<ZipJob, String> {
        let entries = zip_entries(|at, len| archive.read(at, len), archive.len())?;
        check_zip_limits(&entries, MAX_ZIP_TOTAL_BYTES, MAX_ZIP_ENTRIES)?;
        let total_bytes = entries.iter().map(|e| e.usize).sum();
        Ok(ZipJob {
            source: ZipArchive::Stored(archive),
            entries,
            next: 0,
            vfs: Vfs::new(),
            done_bytes: 0,
            read_bytes: 0,
            total_bytes,
        })
    }

    /// Check entries until about `budget` uncompressed bytes were produced. Returns true when
    /// every entry has been read.
    pub fn step(&mut self, budget: u64) -> Result<bool, String> {
        let mut spent = 0;
        while let Some(e) = self.entries.get(self.next) {
            if spent >= budget {
                return Ok(false);
            }
            let data = read_zip_member(&self.source, e.method, e.csize, e.usize, e.local)
                .ok_or_else(|| format!("zip: {}: could not read entry", e.name))?;
            self.read_bytes = self.read_bytes.saturating_add(data.len() as u64);
            if self.read_bytes > MAX_ZIP_TOTAL_BYTES {
                return Err(total_limit_exceeded(MAX_ZIP_TOTAL_BYTES));
            }
            spent += e.usize.max(data.len() as u64);
            self.done_bytes += e.usize;
            index_entries(
                &mut self.vfs,
                self.source.clone(),
                std::slice::from_ref(e),
                "",
            );
            self.next += 1;
        }
        Ok(true)
    }

    pub fn entries_done(&self) -> usize {
        self.next
    }

    pub fn entries_total(&self) -> usize {
        self.entries.len()
    }

    pub fn current(&self) -> &str {
        self.entries
            .get(self.next.saturating_sub(1))
            .map_or("", |e| e.name.as_str())
    }

    pub fn fraction(&self) -> f32 {
        if self.total_bytes == 0 {
            return if self.next >= self.entries.len() {
                1.0
            } else {
                0.0
            };
        }
        (self.done_bytes as f64 / self.total_bytes as f64) as f32
    }

    pub fn into_vfs(self) -> Vfs {
        self.vfs
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sliced_import_reads_the_same_files_as_an_eager_one() {
        let zip = include_bytes!("../../../../assets/mugen/elecbyte.zip");
        let mut eager = Vfs::new();
        super::super::add_zip(&mut eager, zip, "").unwrap();
        let mut job = ZipJob::new(zip.to_vec().into()).unwrap();
        let mut steps = 0;
        while !job.step(64 << 10).unwrap() {
            steps += 1;
            assert!(job.fraction() <= 1.0);
        }
        assert!(steps > 1);
        assert_eq!(job.entries_done(), job.entries_total());
        let sliced = job.into_vfs();
        assert!(sliced.keys().eq(eager.keys()));
        assert!(eager
            .keys()
            .all(|key| sliced.get(key).unwrap().as_slice() == eager.get(key).unwrap().as_slice()));
    }

    #[test]
    fn a_damaged_file_stops_the_import_instead_of_failing_later_in_a_fight() {
        let mut zip = include_bytes!("../../../../assets/mugen/elecbyte.zip").to_vec();
        let end = zip.len() / 2;
        zip[1000..end].fill(0xff);
        let mut job = ZipJob::new(zip.into()).unwrap();
        assert!(job.step(u64::MAX).is_err());
    }

    #[test]
    fn garbage_is_an_error_not_a_hang() {
        assert!(ZipJob::new(vec![1, 2, 3, 4, 5].into()).is_err());
    }
}
