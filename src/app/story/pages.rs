#[path = "pages/briefing.rs"]
mod briefing;
#[path = "pages/cover.rs"]
mod cover;
#[path = "pages/intro.rs"]
mod intro;
#[path = "pages/mercy.rs"]
mod mercy;
#[path = "pages/outcome.rs"]
mod outcome;
#[path = "pages/pact.rs"]
mod pact;
#[path = "pages/talk.rs"]
mod talk;

use crate::app::App;
use crate::comic::{panel::Panel, tone, INK, PAPER};
use crate::gfx::*;
use crate::poly;
use crate::ui::*;

const EDGE: f32 = 5.0;
const PROMPT: (f32, f32, f32, f32) = (VW / 2.0 - 224.0, 664.0, 448.0, 44.0);

pub(super) fn calm() -> bool {
    crate::tweaks::current().reduce_motion
}

pub(super) fn settled(t: f32) -> f32 {
    if calm() && t > 0.0 {
        99.0
    } else {
        t
    }
}

pub(super) fn deep(color: Color, k: f32) -> Color {
    poly::lerp_c(INK, color, k)
}

impl App {
    pub(crate) fn story_paper(&self, accent: Color, heading: &str, folio: &str) {
        let ui = &self.ui;
        let (left, top) = (-ui.ox / ui.s, -ui.oy / ui.s);
        let (wide, tall) = (screen_width() / ui.s, screen_height() / ui.s);
        ui.rect(left, top, wide, tall, PAPER);
        tone::halftone(
            ui,
            Rect::new(left, VH * 0.45, wide, VH * 0.55 - top),
            tone::Dense::Bottom,
            alpha(poly::lerp_c(PAPER, accent, 0.45), 0.55),
        );
        ui.text(heading, 28.0, 42.0, 18.0, INK, Align::Left, true);
        ui.text(folio, VW - 28.0, 42.0, 18.0, INK, Align::Right, true);
    }

    pub(crate) fn story_panel(
        &mut self,
        panel: &Panel,
        (top, bottom): (Color, Color),
        paint: impl FnOnce(&mut App),
    ) {
        panel.drop_shadow(&self.ui);
        panel.fill(&self.ui, top, bottom);
        self.story_panel_ink(panel, paint);
    }

    pub(crate) fn story_panel_ink(&mut self, panel: &Panel, paint: impl FnOnce(&mut App)) {
        set_clip(Some(&panel.screen(&self.ui)));
        paint(self);
        set_clip(None);
        panel.border(&self.ui, EDGE, INK);
    }

    pub(crate) fn story_page_prompt(&self, prompt: &str, accent: Color) -> bool {
        let (x, y, w, h) = PROMPT;
        let hover = self.hover_rect(x, y, w, h);
        let shape = poly::slanted(
            self.ui.x(x),
            self.ui.y(y),
            w * self.ui.s,
            h * self.ui.s,
            14.0 * self.ui.s,
        );
        poly::solid(&shape, if hover { deep(accent, 0.4) } else { INK });
        poly::outline(&shape, 2.0 * self.ui.s, accent);
        self.ui
            .text(prompt, VW / 2.0, y + 30.0, 21.0, WHITE, Align::Center, true);
        self.tapped_in(x, y, w, h)
    }
}
