use super::cache;
use super::find::{fnv, FNV_OFFSET};
use super::zip::read_zip_member;
#[cfg(not(target_arch = "wasm32"))]
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};

pub trait ByteStore: Send + Sync {
    fn len(&self) -> u64;
    fn read(&self, at: u64, len: usize) -> Option<Vec<u8>>;
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl ByteStore for Vec<u8> {
    fn len(&self) -> u64 {
        Vec::len(self) as u64
    }
    fn read(&self, at: u64, len: usize) -> Option<Vec<u8>> {
        let start = usize::try_from(at).ok()?;
        Some(self.get(start..start.checked_add(len)?)?.to_vec())
    }
}

#[derive(Clone)]
pub struct Blob {
    store: Arc<dyn ByteStore>,
    at: u64,
    len: u64,
}

impl Blob {
    pub fn new(store: Arc<dyn ByteStore>) -> Blob {
        let len = store.len();
        Blob { store, at: 0, len }
    }
    pub fn slice(&self, at: u64, len: u64) -> Option<Blob> {
        (at.checked_add(len)? <= self.len).then(|| Blob {
            store: self.store.clone(),
            at: self.at + at,
            len,
        })
    }
    pub fn content_hash(&self) -> Option<String> {
        let mut hash = FNV_OFFSET;
        let mut at = 0;
        while at < self.len {
            let chunk = self.read(at, (self.len - at).min(1 << 20) as usize)?;
            hash = fnv(hash, &chunk);
            at += chunk.len() as u64;
        }
        Some(format!("{hash:016x}"))
    }
    pub fn to_vec(&self) -> Option<Vec<u8>> {
        self.read(0, usize::try_from(self.len).ok()?)
    }
}

impl From<Vec<u8>> for Blob {
    fn from(bytes: Vec<u8>) -> Blob {
        Blob::new(Arc::new(bytes))
    }
}

impl ByteStore for Blob {
    fn len(&self) -> u64 {
        self.len
    }
    fn read(&self, at: u64, len: usize) -> Option<Vec<u8>> {
        if at.checked_add(len as u64)? > self.len {
            return None;
        }
        self.store.read(self.at + at, len)
    }
}

#[derive(Clone)]
pub(crate) enum ZipArchive {
    Stored(Blob),
    #[cfg(not(target_arch = "wasm32"))]
    Disk(Arc<PathBuf>),
}

pub(crate) enum Source {
    /// Payload already in memory (imports, bundled packs, generated data).
    Bytes(Arc<Vec<u8>>),
    Stored(Blob),
    /// File on disk, read when requested.
    #[cfg(not(target_arch = "wasm32"))]
    Disk(Arc<PathBuf>),
    /// Member of a zip archive, inflated when requested.
    Zip {
        archive: ZipArchive,
        method: u16,
        csize: u64,
        usize: u64,
        local: u64,
    },
}

pub(crate) struct File {
    pub(crate) source: Source,
    pub(super) cache: cache::Slot,
    pub(super) digest: OnceLock<u64>,
}

impl File {
    pub(super) fn new(source: Source) -> Self {
        File {
            source,
            cache: Arc::new(Mutex::new(None)),
            digest: OnceLock::new(),
        }
    }

    pub(super) fn len(&self) -> Option<u64> {
        match &self.source {
            Source::Bytes(data) => Some(data.len() as u64),
            Source::Stored(blob) => Some(ByteStore::len(blob)),
            #[cfg(not(target_arch = "wasm32"))]
            Source::Disk(path) => std::fs::metadata(&**path).ok().map(|meta| meta.len()),
            Source::Zip { usize, .. } => Some(*usize),
        }
    }

    pub(super) fn bytes(&self) -> Option<Arc<Vec<u8>>> {
        if let Source::Bytes(data) = &self.source {
            return Some(data.clone());
        }
        if let Some(hit) = cache::hit(&self.cache) {
            return Some(hit);
        }
        let data = match &self.source {
            Source::Bytes(_) => unreachable!(),
            Source::Stored(blob) => Arc::new(blob.to_vec()?),
            #[cfg(not(target_arch = "wasm32"))]
            Source::Disk(path) => Arc::new(std::fs::read(&**path).ok()?),
            Source::Zip {
                archive,
                method,
                csize,
                usize,
                local,
            } => Arc::new(read_zip_member(archive, *method, *csize, *usize, *local)?),
        };
        cache::keep(&self.cache, &data);
        Some(data)
    }

    pub(super) fn prefix(&self, max_len: usize) -> Option<Vec<u8>> {
        match &self.source {
            Source::Bytes(data) => Some(data[..data.len().min(max_len)].to_vec()),
            Source::Stored(blob) => {
                blob.read(0, max_len.min(usize::try_from(ByteStore::len(blob)).ok()?))
            }
            #[cfg(not(target_arch = "wasm32"))]
            Source::Disk(path) => {
                if let Some(hit) = cache::hit(&self.cache) {
                    return Some(hit[..hit.len().min(max_len)].to_vec());
                }
                let mut file = std::fs::File::open(&**path).ok()?;
                read_at(&mut file, 0, max_len)
            }
            Source::Zip {
                archive: archive @ ZipArchive::Stored(_),
                method,
                csize,
                local,
                ..
            } => match cache::hit(&self.cache) {
                Some(data) => Some(data[..data.len().min(max_len)].to_vec()),
                None => super::zip::read_zip_head(archive, *method, *csize, *local, max_len),
            },
            #[cfg(not(target_arch = "wasm32"))]
            Source::Zip { .. } => None,
        }
    }

    /// Cheap content identity: length plus head/tail samples, never a full read
    /// of a multi-megabyte bank. Used to deduplicate imported packs.
    pub(super) fn signature(&self) -> Option<(u64, u64)> {
        let h = |bytes: &[u8]| {
            bytes.iter().fold(super::find::FNV_OFFSET, |h, &b| {
                (h ^ b as u64).wrapping_mul(super::find::FNV_PRIME)
            })
        };
        match &self.source {
            Source::Bytes(_)
            | Source::Stored(_)
            | Source::Zip {
                archive: ZipArchive::Stored(_),
                ..
            } => {
                if let Some(digest) = self.digest.get() {
                    return Some((self.len()?, *digest));
                }
                let data = self.bytes()?;
                Some((data.len() as u64, *self.digest.get_or_init(|| h(&data))))
            }
            #[cfg(not(target_arch = "wasm32"))]
            Source::Disk(path) => {
                let len = std::fs::metadata(&**path).ok()?.len();
                let mut file = std::fs::File::open(&**path).ok()?;
                let head = read_at(&mut file, 0, SAMPLE.min(len as usize))?;
                let tail = read_at(
                    &mut file,
                    len.saturating_sub(SAMPLE as u64),
                    SAMPLE.min(len as usize),
                )?;
                Some((len, h(&head).rotate_left(1) ^ h(&tail)))
            }
            #[cfg(not(target_arch = "wasm32"))]
            Source::Zip {
                archive: ZipArchive::Disk(path),
                csize,
                usize: size,
                ..
            } => {
                let mut file = std::fs::File::open(&**path).ok()?;
                let len = file.metadata().ok()?.len();
                let sample = h(&read_at(&mut file, 0, SAMPLE.min(len as usize))?);
                Some((*size, sample ^ csize.rotate_left(17) ^ size.rotate_left(33)))
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
const SAMPLE: usize = 64 << 10;

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn read_at(file: &mut std::fs::File, offset: u64, len: usize) -> Option<Vec<u8>> {
    use std::io::{Read, Seek, SeekFrom};
    file.seek(SeekFrom::Start(offset)).ok()?;
    let mut out = vec![0u8; len];
    let mut got = 0;
    while got < len {
        let n = file.read(&mut out[got..]).ok()?;
        if n == 0 {
            break;
        }
        got += n;
    }
    out.truncate(got);
    Some(out)
}
