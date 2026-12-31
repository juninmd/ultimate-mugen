//! Fight loading: the step pipeline's accounting and the sprite atlas warm-up.
//!
//! The warm-up copies sprite sheets into the render atlases in fixed-size chunks, one chunk per
//! loading step (behind the VS screen) or per yielded frame (`App::start_fight`), so no single frame
//! pays for a whole fighter. A 78-fighter M.U.G.E.N port in the browser solved the same problem by
//! letting every sprite stream on first draw; we keep the atlas but pay for it a frame at a time.
use super::*;

/// Bytes of sprite art copied into the atlases per warm-up frame.
///
/// Measured on a desktop GPU: a 1 MiB chunk (individual `write_texture` calls, one per sprite) costs
/// 20-40 ms, so the budget is half that to stay near a 60 Hz frame. A whole native fighter at the
/// 50 % atlas cap (~33 MB of RGBA art) still fits inside the 1.8 s VS splash.
const WARM_BUDGET: u64 = 512 << 10;

pub use super::warm_order::Warm;

impl App {
    pub(super) fn load_total(&self) -> u8 {
        (self.load_plan().len() + 4) as u8
    }

    pub(super) fn load_label(&self, step: u8) -> String {
        let plan = self.load_plan();
        match plan.get(step as usize) {
            Some((_, _, r)) => format!(
                "{} {}…",
                crate::i18n::t("common.loading"),
                self.reg.chars[*r].name
            ),
            None => [
                crate::i18n::tr3(
                    "Montando o cenário…",
                    "Building the stage…",
                    "Montando el escenario…",
                ),
                crate::i18n::tr3(
                    "Preparando a luta…",
                    "Preparing the fight…",
                    "Preparando el combate…",
                ),
                crate::i18n::tr3(
                    "Sintetizando a música…",
                    "Synthesizing the music…",
                    "Sintetizando la música…",
                ),
                crate::i18n::tr3(
                    "Enviando sprites…",
                    "Uploading sprites…",
                    "Enviando sprites…",
                ),
            ][(step as usize - plan.len()).min(3)]
            .to_string(),
        }
    }

    /// One chunk of the sprite atlas warm-up; false while there is still art to copy.
    ///
    /// A fight whose roster did not change keeps the atlases it already filled, so a rematch copies
    /// nothing instead of flushing the texture cache and uploading everything again.
    pub(super) fn warm_step(&mut self) -> bool {
        ume_shell::watchdog::label("load:sprites");
        if self.pending.warm.jobs.is_empty() {
            let Some(sess) = self.pending.sess.as_ref() else {
                return true;
            };
            let mut fighters: Vec<Arc<CharDef>> = vec![];
            let mut key = String::new();
            for f in &sess.m.fighters {
                if fighters.iter().any(|d| d.id == f.def.id) {
                    continue;
                }
                key.push_str(&f.def.id);
                key.push(';');
                fighters.push(f.def.clone());
            }
            if key != self.warm_key {
                self.g.trim(0);
                self.warm_key = key;
            }
            self.pending.warm = Warm::new(fighters);
        }
        let mut remaining = WARM_BUDGET;
        while let Some(job) = self.pending.warm.next_turn() {
            let (next, used) = self.g.prefetch_step(
                &job.def,
                &job.keys,
                job.at,
                remaining,
                remaining == WARM_BUDGET,
            );
            job.at = next;
            remaining = remaining.saturating_sub(used);
            if job.at < job.keys.len() {
                return false;
            }
        }
        true
    }

    /// Fraction of the warm-up already copied, for a progress bar.
    pub(super) fn warm_progress(&self) -> f32 {
        self.pending.warm.progress()
    }
}
