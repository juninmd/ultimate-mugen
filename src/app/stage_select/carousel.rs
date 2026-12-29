use super::*;
use std::sync::Arc;
use ume_engine::chardef::ImageData;

pub(super) const CARD_W: f32 = 212.0;
pub(super) const CARD_H: f32 = 119.0;
const CARD_GAP: f32 = 20.0;
const CARD_Y: f32 = 548.0;
const CARD_REACH: usize = 6;
const FOCUS_SCALE: f32 = 1.2;
const FOCUS_LIFT: f32 = 16.0;
const RANDOM_THEME: [[u8; 3]; 3] = [[255, 47, 208], [34, 232, 255], [255, 226, 58]];

pub(super) struct Card {
    pub name: String,
    pub theme: [[u8; 3]; 3],
    pub mugen: bool,
}

impl App {
    pub(super) fn stage_card(&self, i: usize) -> Card {
        if i == 0 {
            return Card {
                name: crate::i18n::t("select.random").to_string(),
                theme: RANDOM_THEME,
                mugen: false,
            };
        }
        let s = &self.reg.stages[i - 1];
        Card {
            name: crate::i18n::stage_names::shown(&s.name).to_string(),
            theme: s.thumb,
            mugen: s.mugen,
        }
    }

    pub(super) fn stage_preview_gated(
        &self,
        i: usize,
        requested: &mut bool,
        rested: bool,
    ) -> Option<Arc<ImageData>> {
        let index = i.checked_sub(1)?;
        let started = self.reg.stage_preview_started(index);
        if !started && (*requested || !rested) {
            return None;
        }
        *requested |= !started;
        self.reg.stage_preview(index)
    }

    pub(super) fn stage_counter(&self, view: &[usize], pos: usize) {
        let accent = crate::tweaks::accent(1.0);
        self.ui.text(
            crate::i18n::tr3("CENÁRIO", "STAGE", "ESCENARIO"),
            VW - 44.0,
            126.0,
            15.0,
            alpha(WHITE, 0.8),
            Align::Right,
            false,
        );
        let count = counter_label(view, pos);
        self.ui.text_bold(
            &count,
            VW - 44.0,
            186.0,
            58.0,
            accent,
            Color::new(0.02, 0.02, 0.08, 0.9),
            Align::Right,
        );
    }

    pub(super) fn stage_carousel(
        &mut self,
        view: &[usize],
        pos: usize,
        rested: bool,
        requested: &mut bool,
    ) -> Option<usize> {
        let n = view.len();
        let step = CARD_W + CARD_GAP;
        let center = crate::spring::follow("stage.rail", pos as f32 * step);
        let lo = pos.saturating_sub(CARD_REACH + 1);
        let hi = (pos + CARD_REACH + 2).min(n);
        let edges = crate::wide_art::span(&self.ui);
        let mut clicked = None;
        for k in (lo..hi).filter(|&k| k != pos).chain(std::iter::once(pos)) {
            let focus = k == pos;
            let scale = if focus { FOCUS_SCALE } else { 1.0 };
            let (w, h) = (CARD_W * scale, CARD_H * scale);
            let offset = k as f32 * step - center;
            let clear = CARD_W * (FOCUS_SCALE - 1.0) * 0.5 * (offset / step).clamp(-1.0, 1.0);
            let cx = VW * 0.5 + offset + clear;
            let (x, y) = (
                cx - w * 0.5,
                CARD_Y + CARD_H - h - if focus { FOCUS_LIFT } else { 0.0 },
            );
            if x + w < edges.0 || x > edges.1 {
                continue;
            }
            if self.clicked_rect(x, y, w, h) {
                clicked = Some(k);
            }
            self.stage_card_draw(view[k], x, y, w, h, focus, rested, requested);
        }
        clicked
    }
}

pub(super) fn counter_label(view: &[usize], pos: usize) -> String {
    let total = view.iter().filter(|&&i| i != 0).count();
    match view.get(pos) {
        Some(&i) if i != 0 => {
            let at = view[..=pos].iter().filter(|&&i| i != 0).count();
            format!("{at:02} / {total:02}")
        }
        _ => format!("?? / {total:02}"),
    }
}

#[cfg(test)]
mod counter_tests {
    use super::counter_label;

    #[test]
    fn random_card_is_not_counted_as_a_stage() {
        let view = [0, 3, 7, 9];
        assert_eq!(counter_label(&view, 1), "01 / 03");
        assert_eq!(counter_label(&view, 3), "03 / 03");
    }
}
