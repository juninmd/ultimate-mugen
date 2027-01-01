use crate::app::App;
use crate::gfx::*;
use crate::i18n::tr3;
use crate::story::{branch, pact, text, StoryRun, STAGES};
use crate::ui::*;

impl App {
    pub(super) fn story_codex_detail(&mut self, run: &StoryRun, stage: usize, accent: Color) {
        let def = &STAGES[stage];
        let (panel_x, panel_y, panel_w, panel_h) = (580.0, 190.0, 590.0, 360.0);
        self.ui.adapted_plate(panel_x, panel_y, panel_w, panel_h, Some(accent));
        let arena = def.arena;
        if let Some(image) = crate::stages::illustration_preview(arena) {
            let (x, y, w, h) = (panel_x + 18.0, panel_y + 18.0, panel_w - 36.0, 190.0);
            let (iw, ih) = (image.w as f32, image.h as f32);
            let (sw, sh) = if iw / ih > w / h { (ih * w / h, ih) } else { (iw, iw * h / w) };
            let source = Rect::new((iw - sw) * 0.5, (ih - sh) * 0.5, sw, sh);
            let texture = self.g.texture(&image, true);
            draw_texture_ex(&texture, self.ui.x(x), self.ui.y(y), WHITE, DrawTextureParams {
                dest_size: Some(vec2(w * self.ui.s, h * self.ui.s)),
                source: Some(source), ..Default::default()
            });
            self.ui.rect_lines(x, y, w, h, 2.0, alpha(WHITE, 0.35));
        } else {
            self.ui.rect(panel_x + 18.0, panel_y + 18.0, panel_w - 36.0, 190.0, alpha(BLACK, 0.35));
        }
        let title = text::stage_title(stage);
        self.ui.text_bold(title, panel_x + 24.0, panel_y + 238.0, 30.0, WHITE, BLACK, Align::Left);
        let boss = run_stage_boss_name(stage, run);
        let boss_line = format!("{}: {}", tr3("Chefe", "Boss", "Jefe"), boss);
        self.ui.text(&boss_line, panel_x + 24.0, panel_y + 268.0, 18.0, hex("#ffd080"), Align::Left, false);
        let mut y = panel_y + 298.0;
        if let Some(side) = run.pacts.choice(stage) {
            let lbl = pact::label(stage, side);
            let line = format!("{}: {}", tr3("Pacto", "Pact", "Pacto"), lbl);
            self.ui.text(&line, panel_x + 24.0, y, 18.0, hex("#aaddff"), Align::Left, false);
            y += 24.0;
            let blurb = pact::blurb(stage, side);
            let wrapped = crate::profile::wrap(blurb, panel_w - 48.0, |s| self.ui.measure(s, 15.0, false));
            for line in wrapped.iter().take(2) {
                self.ui.text(line, panel_x + 24.0, y, 15.0, alpha(WHITE, 0.82), Align::Left, false);
                y += 18.0;
            }
        } else if stage < pact::PACT_STAGES {
            self.ui.text(tr3("Pacto: ainda não registrado", "Pact: not recorded yet", "Pacto: aún no registrado"), panel_x + 24.0, y, 18.0, alpha(WHITE, 0.55), Align::Left, false);
            y += 24.0;
        }
        if let Some(point) = branch::point_index(stage) {
            if let Some(road) = run.branch_choices.get(point).copied().and_then(branch::Road::from_u8) {
                let line = format!("{}: {}", tr3("Rota", "Road", "Ruta"), road.label());
                self.ui.text(&line, panel_x + 24.0, y, 18.0, hex("#ffdca8"), Align::Left, false);
            }
        }
    }

    pub(super) fn story_checkpoint_button(&self, x: f32, label: &str, selected: bool, accent: Color) -> bool {
        let (y, w, h) = (586.0, 190.0, 52.0);
        let active = selected || self.hover_rect(x, y, w, h);
        self.ui.adapted_plate(x, y, w, h, active.then_some(accent));
        let size = self.fit_size(label, 20.0, 14.0, w - 20.0);
        self.ui.text(label, x + w * 0.5, y + 33.0, size, WHITE, Align::Center, true);
        self.tapped_in(x, y, w, h)
    }
}

pub(super) fn run_stage_boss_name(stage: usize, run: &StoryRun) -> String {
    if let Some(st) = run.script().stage(stage) { return st.boss.clone(); }
    STAGES[stage].boss.to_string()
}
