use super::*;
use ume_engine::chardef::Sprite;

const DECODE_SLICE_SECS: f64 = 0.004;
const REST_SECS: f32 = 0.15;

pub(super) struct ThumbBudget {
    spent: f64,
    streamed: bool,
}

impl ThumbBudget {
    pub(super) fn new(streamed: bool) -> Self {
        ThumbBudget {
            spent: 0.0,
            streamed,
        }
    }

    fn open(&self) -> bool {
        self.spent < DECODE_SLICE_SECS
    }
}

impl App {
    pub(super) fn roster_thumb(&self, index: usize, budget: &mut ThumbBudget) -> Option<Sprite> {
        let entry = &self.reg.chars[index];
        if entry.mugen {
            if !budget.streamed
                && !entry.broken.get()
                && self.sel_dwell > REST_SECS
                && !entry.has_portrait_attempt()
            {
                entry.stream_portrait();
                budget.streamed = true;
            }
            return entry.portrait();
        }
        if let Some(cached) = entry.cached_tile_portrait(1) {
            return cached;
        }
        if !budget.open() {
            return None;
        }
        let started = get_time();
        let thumb = entry.tile_portrait(1);
        budget.spent += get_time() - started;
        thumb
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frame_stops_decoding_faces_once_its_slice_is_spent() {
        let mut budget = ThumbBudget::new(false);
        assert!(budget.open());
        budget.spent += DECODE_SLICE_SECS;
        assert!(
            !budget.open(),
            "the remaining faces wait for the next frame"
        );
    }
}
