use super::*;
use ume_engine::chardef::Sprite;

const DECODE_SLICE_SECS: f64 = 0.004;

pub(super) struct ThumbBudget {
    spent: f64,
}

impl ThumbBudget {
    pub(super) fn new(preview_compiled: bool) -> Self {
        let spent = if preview_compiled && cfg!(target_arch = "wasm32") {
            DECODE_SLICE_SECS
        } else {
            0.0
        };
        ThumbBudget { spent }
    }

    fn open(&self) -> bool {
        self.spent < DECODE_SLICE_SECS
    }

    fn run<T>(&mut self, work: impl FnOnce() -> T) -> T {
        let clock = ume_shell::Clock::now();
        let made = work();
        self.spent += clock.elapsed().as_secs_f64();
        made
    }
}

impl App {
    pub(super) fn roster_thumb(&self, index: usize, budget: &mut ThumbBudget) -> Option<Sprite> {
        let entry = &self.reg.chars[index];
        if entry.mugen {
            if budget.open() && !entry.broken.get() && !entry.has_portrait_attempt() {
                budget.run(|| entry.stream_portrait());
            }
            return entry.portrait();
        }
        if let Some(cached) = entry.cached_tile_portrait(1) {
            return cached;
        }
        if !budget.open() {
            return None;
        }
        budget.run(|| entry.tile_portrait(1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frame_stops_decoding_faces_once_its_slice_is_spent() {
        let mut budget = ThumbBudget::new(false);
        assert!(budget.open());
        budget.run(|| {
            std::thread::sleep(std::time::Duration::from_secs_f64(DECODE_SLICE_SECS));
        });
        assert!(
            !budget.open(),
            "the remaining faces wait for the next frame"
        );
    }
}
