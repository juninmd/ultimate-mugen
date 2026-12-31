//! SFF v1 decoder (PCX subfiles). Split out of `sff.rs` so that file can stay
//! within its size budget; the logic is unchanged.

use super::{empty_sprite, DecodedSff, DecodedSprite, Palette, MAX_SPRITE_PIXELS};
use crate::pcx::{
    decode_pcx_rle, find_pcx_palette, raw_rows, read_pcx_header, read_rgb_palette, PCX_HEADER_SIZE,
};
use crate::Reader;
use std::collections::HashMap;
use std::sync::Arc;

// ---------------------------------------------------------------------------
// SFF v1
// ---------------------------------------------------------------------------

struct V1Job<'a> {
    pcx: &'a [u8],
    h: crate::pcx::PcxHeader,
    same_pal: bool,
    keep: bool,
}

#[derive(Default)]
struct PaletteBook<'a> {
    palettes: Vec<Palette>,
    known: HashMap<&'a [u8], usize>,
    last: Option<(&'a [u8], usize)>,
}

impl<'a> PaletteBook<'a> {
    fn entry(&mut self, raw: &'a [u8], (group, index): (i32, i32)) -> (Option<Arc<Vec<u8>>>, i32) {
        let seen = self.last.filter(|(last, _)| *last == raw).map(|(_, at)| at);
        let at = seen.unwrap_or_else(|| {
            *self.known.entry(raw).or_insert_with(|| {
                let data = Arc::new(read_rgb_palette(raw, 0));
                self.palettes.push(Palette { group, index, data });
                self.palettes.len() - 1
            })
        });
        self.last = Some((raw, at));
        (Some(self.palettes[at].data.clone()), at as i32)
    }
}

struct Entry {
    sprite: DecodedSprite,
    link: usize,
    has_data: bool,
    linked: bool,
}

fn mark_kept(
    entries: &[Entry],
    jobs: &mut [V1Job],
    wanted: impl Fn(i32, i32) -> bool,
) -> Vec<bool> {
    let mut kept: Vec<bool> = entries
        .iter()
        .map(|e| wanted(e.sprite.group, e.sprite.index))
        .collect();
    for (i, entry) in entries.iter().enumerate().rev() {
        if kept[i] && !entry.has_data && entry.link < i {
            kept[entry.link] = true;
        }
    }
    let with_data = entries
        .iter()
        .zip(&kept)
        .filter(|(entry, _)| entry.has_data);
    for (job, (_, keep)) in jobs.iter_mut().zip(with_data) {
        job.keep = *keep;
    }
    kept
}

fn palette_of_skipped(j: &V1Job) -> Option<usize> {
    let marker = j
        .pcx
        .len()
        .checked_sub(769)
        .filter(|&at| at >= PCX_HEADER_SIZE && j.pcx[at] == 0x0c);
    marker
        .map(|at| at + 1)
        .or_else(|| find_pcx_palette(j.pcx, decode_job(j).1))
}

fn decode_job(j: &V1Job) -> (Arc<Vec<u8>>, usize) {
    if j.h.encoding == 1 {
        let (px, end) = decode_pcx_rle(
            j.pcx,
            j.h.width,
            j.h.height,
            j.h.bytes_per_line,
            PCX_HEADER_SIZE,
            j.pcx.len(),
        );
        return (Arc::new(px), end);
    }
    let row = j.h.bytes_per_line as usize;
    let px = raw_rows(j.pcx, j.h.width as usize, j.h.height as usize, row);
    (Arc::new(px), PCX_HEADER_SIZE + j.h.height as usize * row)
}

/// SFF v1 layout:
///   header: [0]sig(12) [12]ver(4) [16]numGroups u32 [20]numImages u32
///           [24]firstSubfileOffset u32 [28]subheaderSize u32 [32]paletteType u8
///   subfile: [0]next u32 [4]length u32 [8]axisX i16 [10]axisY i16 [12]group u16
///            [14]index u16 [16]linkIndex u16 [18]samePalette u8 [19]comment(13)
///            followed by PCX data (length bytes; 0 => linked sprite).
pub(super) fn decode_sff_v1(buf: &[u8], wanted: impl Fn(i32, i32) -> bool) -> DecodedSff {
    let r = Reader(buf);
    let count = (r.u32(20) as usize).min(buf.len() / 32 + 1);
    let mut ofs = r.u32(24) as usize;
    let mut book = PaletteBook::default();
    let mut prev: Option<(Option<Arc<Vec<u8>>>, i32)> = None;
    let mut prev_adjacent = false;
    let shared_mode = r.u8(32) == 1;
    let mut shared: Option<(Option<Arc<Vec<u8>>>, i32)> = None;

    let mut entries: Vec<Entry> = Vec::with_capacity(count);
    let mut jobs: Vec<V1Job> = Vec::with_capacity(count.min(8192));

    for _ in 0..count {
        if ofs == 0 || ofs.saturating_add(32) > buf.len() {
            break;
        }
        let next = r.u32(ofs) as usize;
        let length = r.u32(ofs + 4) as usize;
        let sprite = empty_sprite(
            r.u16(ofs + 12) as i32,
            r.u16(ofs + 14) as i32,
            r.i16(ofs + 8) as i32,
            r.i16(ofs + 10) as i32,
        );
        let link = r.u16(ofs + 16) as usize;
        let same_pal = r.u8(ofs + 18) != 0;
        let data_start = ofs + 32;
        let mut has_data = false;

        if length > 0 {
            let block_end = if next > data_start {
                next
            } else {
                data_start.saturating_add(length)
            }
            .min(buf.len());
            let pcx = &buf[data_start..block_end];
            if let Some(h) = read_pcx_header(pcx).ok().filter(|h| {
                (h.width as usize).saturating_mul(h.height as usize) <= MAX_SPRITE_PIXELS
            }) {
                has_data = true;
                jobs.push(V1Job {
                    pcx,
                    h,
                    same_pal,
                    keep: false,
                });
            }
        }
        entries.push(Entry {
            sprite,
            link,
            has_data,
            linked: length == 0,
        });
        ofs = next;
    }

    let kept = mark_kept(&entries, &mut jobs, wanted);
    let decoded: Vec<(Arc<Vec<u8>>, Option<usize>)> = crate::par::map(&jobs, |j| {
        if !j.keep {
            return (Arc::default(), None);
        }
        let (px, end) = decode_job(j);
        (px, find_pcx_palette(j.pcx, end))
    });

    let mut sprites: Vec<DecodedSprite> = Vec::with_capacity(entries.len());
    let mut job_iter = jobs.into_iter().zip(decoded);
    for (entry, keep) in entries.into_iter().zip(kept) {
        let Entry {
            sprite: mut spr,
            link,
            has_data,
            linked,
        } = entry;
        if has_data {
            let (j, (px, palette_at)) = job_iter.next().expect("sff v1 job order");
            if keep {
                (spr.width, spr.height) = (j.h.width, j.h.height);
                spr.indexed = Some(px);
            }
            let inherited = match (j.same_pal, shared_mode) {
                (true, true) => shared.clone().or_else(|| prev.clone()),
                (true, false) if prev_adjacent => prev.clone(),
                _ => None,
            };
            let own = || {
                let at = if keep {
                    palette_at
                } else {
                    palette_of_skipped(&j)
                }?;
                Some(book.entry(j.pcx.get(at..at + 768)?, (spr.group, spr.index)))
            };
            (spr.palette, spr.palette_index) = inherited
                .or_else(own)
                .or_else(|| prev.clone().filter(|_| prev_adjacent))
                .unwrap_or((None, -1));
            if shared.is_none() && spr.palette.is_some() && spr.group != 9000 {
                shared = Some((spr.palette.clone(), spr.palette_index));
            }
        } else if let Some(src) = sprites.get(link) {
            if keep {
                (spr.width, spr.height) = (src.width, src.height);
                spr.indexed = src.indexed.clone();
                spr.rgba = src.rgba.clone();
            }
            spr.palette = src.palette.clone();
            spr.palette_index = src.palette_index;
        }
        if !linked {
            prev_adjacent = has_data;
            if prev_adjacent {
                prev = Some((spr.palette.clone(), spr.palette_index));
            }
        }
        sprites.push(spr);
    }

    DecodedSff {
        version: 1,
        sprites,
        palettes: book.palettes,
    }
}
