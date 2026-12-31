use crate::sff::DecodedSff;
use std::collections::HashMap;
use std::sync::Arc;

const PORTRAIT_GROUP: i32 = 9000;
const WORTH_CROPPING: usize = 8;
const WORD: usize = 16;
const ALPHA: u128 = 0xff000000_ff000000_ff000000_ff000000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ink {
    pub left: u32,
    pub top: u32,
    pub width: u32,
    pub height: u32,
}

impl Ink {
    fn area(&self) -> usize {
        self.width as usize * self.height as usize
    }
}

pub fn keeps_canvas(group: i32) -> bool {
    group == PORTRAIT_GROUP
}

fn word(bytes: &[u8], mask: u128) -> u128 {
    let mut padded = [0; WORD];
    padded[..bytes.len()].copy_from_slice(bytes);
    u128::from_le_bytes(padded) & mask
}

fn first_drawn(row: &[u8], mask: u128) -> Option<usize> {
    row.chunks(WORD).enumerate().find_map(|(at, bytes)| {
        let bits = word(bytes, mask);
        (bits != 0).then(|| at * WORD + bits.trailing_zeros() as usize / 8)
    })
}

fn last_drawn(row: &[u8], mask: u128) -> Option<usize> {
    row.chunks(WORD).enumerate().rev().find_map(|(at, bytes)| {
        let bits = word(bytes, mask);
        (bits != 0).then(|| at * WORD + WORD - 1 - bits.leading_zeros() as usize / 8)
    })
}

fn ink(pixels: &[u8], width: u32, height: u32, channels: usize) -> Ink {
    let mask = if channels == 4 { ALPHA } else { u128::MAX };
    let (mut left, mut right) = (width as usize, 0);
    let (mut top, mut bottom) = (None, 0);
    for (y, row) in pixels
        .chunks_exact(width as usize * channels)
        .take(height as usize)
        .enumerate()
    {
        let Some(first) = first_drawn(row, mask) else {
            continue;
        };
        let last = last_drawn(row, mask).unwrap_or(first);
        left = left.min(first / channels);
        right = right.max(last / channels + 1);
        top.get_or_insert(y);
        bottom = y + 1;
    }
    match top {
        Some(top) => Ink {
            left: left as u32,
            top: top as u32,
            width: (right - left) as u32,
            height: (bottom - top) as u32,
        },
        None => Ink {
            left: 0,
            top: 0,
            width: 1,
            height: 1,
        },
    }
}

pub fn crop(pixels: &[u8], width: u32, height: u32, channels: usize) -> Option<(Ink, Vec<u8>)> {
    let canvas = width as usize * height as usize;
    if canvas == 0 || pixels.len() < canvas * channels {
        return None;
    }
    let ink = ink(pixels, width, height, channels);
    if (canvas - ink.area()) * WORTH_CROPPING < canvas {
        return None;
    }
    let (stride, start, length) = (
        width as usize * channels,
        ink.left as usize * channels,
        ink.width as usize * channels,
    );
    let mut kept = Vec::with_capacity(ink.area() * channels);
    for row in pixels
        .chunks_exact(stride)
        .skip(ink.top as usize)
        .take(ink.height as usize)
    {
        kept.extend_from_slice(&row[start..start + length]);
    }
    Some((ink, kept))
}

type Cropped = Option<(Ink, Arc<Vec<u8>>)>;

pub fn crop_all(sff: &mut DecodedSff) {
    let mut shared: HashMap<(usize, u32, u32), (Arc<Vec<u8>>, Cropped)> = HashMap::new();
    for sprite in sff
        .sprites
        .iter_mut()
        .filter(|sprite| !keeps_canvas(sprite.group))
    {
        let (width, height) = (sprite.width, sprite.height);
        let (pixels, channels) = match (&mut sprite.indexed, &mut sprite.rgba) {
            (Some(pixels), _) => (pixels, 1),
            (None, Some(pixels)) => (pixels, 4),
            (None, None) => continue,
        };
        let fresh = |pixels: &Arc<Vec<u8>>| {
            crop(pixels, width, height, channels).map(|(ink, kept)| (ink, Arc::new(kept)))
        };
        let key = (Arc::as_ptr(pixels) as usize, width, height);
        let cropped = match shared.get(&key) {
            Some((_, cropped)) => cropped.clone(),
            None => {
                let cropped = fresh(pixels);
                if Arc::strong_count(pixels) > 1 {
                    shared.insert(key, (pixels.clone(), cropped.clone()));
                }
                cropped
            }
        };
        if let Some((ink, kept)) = cropped {
            *pixels = kept;
            sprite.axis_x -= ink.left as i32;
            sprite.axis_y -= ink.top as i32;
            sprite.width = ink.width;
            sprite.height = ink.height;
        }
    }
}

#[cfg(test)]
#[path = "sprite_border/tests.rs"]
mod tests;
