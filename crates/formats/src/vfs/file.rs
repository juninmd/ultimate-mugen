use super::archive::{File, Source};
use std::sync::Arc;

pub enum VfsFile<'a> {
    Borrowed(&'a [u8]),
    Shared(Arc<Vec<u8>>),
}

impl VfsFile<'_> {
    pub fn as_slice(&self) -> &[u8] {
        match self {
            VfsFile::Borrowed(b) => b,
            VfsFile::Shared(a) => a.as_slice(),
        }
    }
    pub fn len(&self) -> usize {
        self.as_slice().len()
    }
    pub fn is_empty(&self) -> bool {
        self.as_slice().is_empty()
    }
    pub fn to_vec(&self) -> Vec<u8> {
        self.as_slice().to_vec()
    }
}

impl std::ops::Deref for VfsFile<'_> {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        self.as_slice()
    }
}

impl AsRef<[u8]> for VfsFile<'_> {
    fn as_ref(&self) -> &[u8] {
        self.as_slice()
    }
}

impl Clone for VfsFile<'_> {
    fn clone(&self) -> Self {
        match self {
            VfsFile::Borrowed(b) => VfsFile::Borrowed(b),
            VfsFile::Shared(a) => VfsFile::Shared(a.clone()),
        }
    }
}

impl std::fmt::Debug for VfsFile<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.as_slice().fmt(f)
    }
}

impl PartialEq<[u8]> for VfsFile<'_> {
    fn eq(&self, other: &[u8]) -> bool {
        self.as_slice() == other
    }
}

impl<const N: usize> PartialEq<&[u8; N]> for VfsFile<'_> {
    fn eq(&self, other: &&[u8; N]) -> bool {
        self.as_slice() == *other
    }
}

impl PartialEq<&[u8]> for VfsFile<'_> {
    fn eq(&self, other: &&[u8]) -> bool {
        self.as_slice() == *other
    }
}

#[derive(Clone)]
pub struct FileHandle(Arc<File>);

impl FileHandle {
    pub(super) fn new(file: Arc<File>) -> FileHandle {
        FileHandle(file)
    }
    pub fn bytes(&self) -> Option<Arc<Vec<u8>>> {
        self.0.bytes()
    }
    pub fn digest(&self) -> Option<u64> {
        self.0.digest.get().copied()
    }
    pub fn trust_digest(&self, digest: u64) {
        let _ = self.0.digest.set(digest);
    }
    pub fn size(&self) -> u64 {
        self.0.len().unwrap_or(0)
    }
}

impl From<Vec<u8>> for FileHandle {
    fn from(data: Vec<u8>) -> Self {
        FileHandle(Arc::new(File::new(Source::Bytes(Arc::new(data)))))
    }
}
