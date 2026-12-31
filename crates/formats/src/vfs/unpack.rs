use super::archive::{Blob, ByteStore, File, Source, ZipArchive};
use super::zip::LOCAL_SIG;
use super::{cache, Vfs};
use crate::Reader;
use miniz_oxide::inflate::core::{decompress, inflate_flags, DecompressorOxide};
use miniz_oxide::inflate::TINFLStatus;
use std::sync::Arc;

const FEED: u64 = 32 << 10;
const WORTH_SLICING: u64 = 1 << 20;

pub struct Unpacking {
    file: Arc<File>,
    packed: Blob,
    read: u64,
    state: Box<DecompressorOxide>,
    out: Vec<u8>,
    written: usize,
    done: bool,
    held: bool,
}

fn member_bytes(pack: &Blob, local: u64, csize: u64) -> Option<Blob> {
    let header = pack.read(local, 30)?;
    let r = Reader(&header);
    let start = local + 30 + r.u16(26) as u64 + r.u16(28) as u64;
    (r.u32(0) == LOCAL_SIG).then(|| pack.slice(start, csize))?
}

impl Vfs {
    pub fn unpack_in_slices(&self, key: &str) -> Option<Unpacking> {
        let file = self.files.get(key)?;
        let Source::Zip {
            archive: ZipArchive::Stored(pack),
            method: 8,
            csize,
            usize: size,
            local,
        } = &file.source
        else {
            return None;
        };
        if *size < WORTH_SLICING || cache::hit(&file.cache).is_some() {
            return None;
        }
        Some(Unpacking {
            file: file.clone(),
            packed: member_bytes(pack, *local, *csize)?,
            read: 0,
            state: Box::default(),
            out: vec![0; usize::try_from(*size).ok()?],
            written: 0,
            done: false,
            held: false,
        })
    }
}

impl Unpacking {
    pub fn step(&mut self, mut go_on: impl FnMut() -> bool) -> bool {
        while !self.done {
            match self.feed() {
                Some(TINFLStatus::NeedsMoreInput) => {}
                Some(TINFLStatus::Done) if self.written == self.out.len() => self.publish(),
                _ => self.done = true,
            }
            if !go_on() {
                break;
            }
        }
        self.done
    }

    fn feed(&mut self) -> Option<TINFLStatus> {
        let left = self.packed.len() - self.read;
        let part = self.packed.read(self.read, left.min(FEED) as usize)?;
        let mut flags = inflate_flags::TINFL_FLAG_USING_NON_WRAPPING_OUTPUT_BUF;
        if left > FEED {
            flags |= inflate_flags::TINFL_FLAG_HAS_MORE_INPUT;
        }
        let (status, used, made) =
            decompress(&mut self.state, &part, &mut self.out, self.written, flags);
        self.read += used as u64;
        self.written += made;
        Some(status)
    }

    fn publish(&mut self) {
        let data = Arc::new(std::mem::take(&mut self.out));
        cache::keep(&self.file.cache, &data);
        if cache::hit(&self.file.cache).is_none() {
            cache::hold(&self.file.cache, Some(data));
            self.held = true;
        }
        self.done = true;
    }
}

impl Drop for Unpacking {
    fn drop(&mut self) {
        if self.held {
            cache::hold(&self.file.cache, None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{add_zip, index_zip};
    use super::*;

    const PACK: &[u8] = include_bytes!("../../../../assets/mugen/elecbyte.zip");
    const SPRITES: &str = "chars/kfm720/kfm720.sff";

    fn packed() -> Vfs {
        let mut vfs = Vfs::new();
        index_zip(&mut vfs, PACK.to_vec().into(), "").unwrap();
        vfs
    }

    #[test]
    fn a_big_file_is_unpacked_a_little_per_frame_and_leaves_memory_afterwards() {
        let mut whole = Vfs::new();
        add_zip(&mut whole, PACK, "").unwrap();
        let vfs = packed();
        let in_memory = || cache::hit(&vfs.files[SPRITES].cache).is_some();
        let mut job = vfs.unpack_in_slices(SPRITES).unwrap();
        let mut frames = 1;
        while !job.step(|| false) {
            assert!(!in_memory(), "half a file is never served");
            frames += 1;
        }
        assert!(frames > 10, "{frames} frames");
        assert!(in_memory());
        assert_eq!(
            vfs.get(SPRITES).unwrap(),
            whole.get(SPRITES).unwrap().as_slice()
        );
        let big = whole.get(SPRITES).unwrap().len() > cache::MAX_FILE;
        drop(job);
        assert_eq!(in_memory(), !big);
    }

    #[test]
    fn small_files_and_files_in_memory_are_read_at_once() {
        let vfs = packed();
        assert!(vfs.unpack_in_slices("chars/kfm720/kfm720.def").is_none());
        assert!(vfs.unpack_in_slices("missing").is_none());
        let mut job = vfs.unpack_in_slices(SPRITES).unwrap();
        assert!(job.step(|| true));
        assert!(vfs.unpack_in_slices(SPRITES).is_none());
    }

    #[test]
    fn a_damaged_file_ends_the_job_without_serving_it() {
        let mut job = packed().unpack_in_slices(SPRITES).unwrap();
        job.packed = vec![0xff; 100].into();
        assert!(job.step(|| true));
        assert!(cache::hit(&job.file.cache).is_none());
    }
}
