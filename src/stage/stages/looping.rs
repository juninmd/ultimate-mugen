use super::Stage;
#[cfg(any(target_arch = "wasm32", test))]
use super::StageArt;
use std::sync::Arc;
use ume_engine::chardef::ImageData;

#[cfg(not(target_arch = "wasm32"))]
pub use ume_content::STAGE_LOOP_FRAMES;
pub use ume_content::STAGE_LOOP_IDS;

pub(super) const KEYFRAME_COUNT: usize = 8;
const LOOP_TICKS: usize = 64;
const SMOOTH_LOOP_TICKS: usize = 96;

#[cfg(not(target_arch = "wasm32"))]
pub fn frames(id: &str) -> Vec<Arc<ImageData>> {
    static FRAMES: std::sync::OnceLock<std::sync::Mutex<Option<(String, Vec<Arc<ImageData>>)>>> =
        std::sync::OnceLock::new();
    let mut cache = FRAMES
        .get_or_init(|| std::sync::Mutex::new(None))
        .lock()
        .unwrap();
    if let Some((_, images)) = cache.as_ref().filter(|(cached_id, _)| cached_id == id) {
        return images.clone();
    }
    let Some((_, bytes)) = STAGE_LOOP_FRAMES
        .iter()
        .find(|(stage_id, _)| *stage_id == id)
    else {
        return Vec::new();
    };
    let images = ume_formats::par::map(bytes, |raw| {
        decode_loop_frame(raw).expect("stage loop frame")
    });
    *cache = Some((id.to_string(), images.clone()));
    images
}

fn decode_loop_frame(bytes: &[u8]) -> Result<Arc<ImageData>, String> {
    let png = ume_formats::png::decode_png(bytes).map_err(|error| error.to_string())?;
    let rgba = png
        .rgba
        .clone()
        .unwrap_or_else(|| ume_formats::png::png_indexed_to_rgba(&png));
    Ok(ImageData::new(png.width, png.height, rgba))
}

#[cfg(target_arch = "wasm32")]
pub use super::web_loop::{frames, stream};

impl Stage {
    #[cfg(target_arch = "wasm32")]
    pub fn loop_frames(&self) -> usize {
        if let StageArt::Illustrated { frames, .. } = &self.art {
            frames.len()
        } else {
            0
        }
    }

    pub fn join_late_frames(&mut self) {
        #[cfg(target_arch = "wasm32")]
        join_late(&mut self.art, || frames(self.id));
    }
}

#[cfg(any(target_arch = "wasm32", test))]
fn join_late(art: &mut StageArt, loaded: impl FnOnce() -> Vec<Arc<ImageData>>) {
    if let StageArt::Illustrated { frames, .. } = art {
        if frames.is_empty() {
            *frames = loaded();
        }
    }
}

pub fn frame_index(game_time: usize, frame_count: usize) -> usize {
    if frame_count == 0 {
        return 0;
    }
    (game_time % LOOP_TICKS) * frame_count / LOOP_TICKS
}

pub fn loop_sample(game_time: usize, frame_count: usize) -> (usize, usize, f32) {
    if frame_count <= 1 {
        return (0, 0, 0.0);
    }
    let phase = (game_time % SMOOTH_LOOP_TICKS) as f32 / SMOOTH_LOOP_TICKS as f32;
    let pos = phase * frame_count as f32;
    let a = (pos.floor() as usize) % frame_count;
    let b = (a + 1) % frame_count;
    let t = (pos - pos.floor()).clamp(0.0, 1.0);
    let mix = t * t * (3.0 - 2.0 * t);
    (a, b, mix)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_frame_counts_preserve_the_cycle() {
        assert_eq!(frame_index(0, 8), 0);
        assert_eq!(frame_index(7, 8), 0);
        assert_eq!(frame_index(8, 8), 1);
        assert_eq!(frame_index(LOOP_TICKS, 8), 0);
        assert_eq!(frame_index(4, 16), 1);
        assert_eq!(frame_index(63, 16), 15);
        assert_eq!(frame_index(LOOP_TICKS, 16), 0);
    }

    #[test]
    fn smooth_loop_wraps_seamlessly_from_last_frame_to_zero() {
        let (a0, b0, m0) = loop_sample(0, 16);
        assert_eq!((a0, b0), (0, 1));
        assert!(m0.abs() < 1e-6);
        let (al, bl, ml) = loop_sample(SMOOTH_LOOP_TICKS - 1, 16);
        assert_eq!((al, bl), (15, 0));
        assert!(ml > 0.7 && ml < 1.0);
        let (aw, bw, mw) = loop_sample(SMOOTH_LOOP_TICKS, 16);
        assert_eq!((aw, bw), (0, 1));
        assert!(mw.abs() < 1e-6);
    }

    #[test]
    fn a_loop_that_arrives_during_the_fight_starts_moving_the_still_backdrop_once() {
        let picture = |shade: u8| ImageData::new(1, 1, vec![shade, 0, 0, 255]);
        let mut art = StageArt::Illustrated {
            image: picture(0),
            frames: vec![],
            ambience: super::super::ambience::profile_for("dojo"),
            span: 0.0,
        };
        join_late(&mut art, Vec::new);
        join_late(&mut art, || vec![picture(1), picture(2)]);
        join_late(&mut art, || {
            panic!("a moving backdrop never asks for its frames again")
        });
        let StageArt::Illustrated { frames, .. } = &art else {
            unreachable!()
        };
        assert_eq!(
            frames.iter().map(|f| f.rgba()[0]).collect::<Vec<_>>(),
            [1, 2]
        );
    }

    #[test]
    fn midpoint_loop_has_sixteen_distinct_full_size_frames() {
        let images = frames("great_wall");
        assert_eq!(images.len(), KEYFRAME_COUNT * 2);
        assert!(images.iter().all(|frame| (frame.w, frame.h) == (1672, 941)));
        assert!(images
            .windows(2)
            .all(|pair| pair[0].rgba() != pair[1].rgba()));
        assert_ne!(
            images.first().unwrap().rgba(),
            images.last().unwrap().rgba()
        );
    }

    #[test]
    fn every_builtin_stage_has_a_complete_motion_loop() {
        assert_eq!(STAGE_LOOP_FRAMES.len(), 28);
        assert!(STAGE_LOOP_FRAMES
            .iter()
            .all(|(_, frames)| frames.len() == KEYFRAME_COUNT * 2));
        for id in super::super::frontiers::FRONTIER_IDS {
            assert!(STAGE_LOOP_IDS.contains(&id), "missing loop for {id}");
        }
        assert!(frames("unknown_stage").is_empty());
    }
}
