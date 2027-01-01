use super::{calm, deep, settled};
use crate::app::comic_cast::{Figure, Look};
use crate::app::App;
use crate::comic::balloon::Caption;
use crate::comic::lettering::{sfx, Sfx};
use crate::comic::panel::{Focus, Panel};
use crate::comic::{tone, INK};
use crate::gfx::*;
use crate::i18n::tr3;
use crate::story::{text, StoryRun, STAGES};
use crate::ui::*;

const FEAT: Panel = Panel::new([(28.0, 58.0), (860.0, 58.0), (740.0, 646.0), (28.0, 646.0)]);
const TALLY: Panel = Panel::new([(880.0, 58.0), (1252.0, 58.0), (1252.0, 318.0), (827.0, 318.0)]);
const NEXT: Panel = Panel::new([(823.0, 336.0), (1252.0, 336.0), (1252.0, 646.0), (760.0, 646.0)]);
const FALL: Panel = Panel::new([(28.0, 58.0), (1252.0, 58.0), (1252.0, 486.0), (28.0, 646.0)]);
const GOLD: Color = Color::new(1.0, 0.82, 0.25, 1.0);
const COLD: Color = Color::new(0.3, 0.4, 0.62, 1.0);
const MOONLIT: Color = Color::new(0.52, 0.62, 0.95, 1.0);
const LYING: i32 = 5150;
const WIN: i32 = 181;
const CAPTION_LINE: f32 = 1.22;

fn caption_height(text: &str, wide: f32, size: f32, measure: impl Fn(&str) -> f32) -> f32 {
    let lines = crate::profile::wrap(text, wide, measure);
    lines.len().max(1) as f32 * size * CAPTION_LINE + size * 0.7
}

impl App {
    pub(crate) fn story_cleared_page(&mut self, run: &StoryRun, accent: Color, t: f32) {
        let t = settled(t);
        let done = run.stage.saturating_sub(1);
        self.story_paper(accent, text::stage_title(done), &format!("{}/{}", done + 1, run.stage_count()));
        let color = Color::new(STAGES[done.min(STAGES.len() - 1)].accent[0], STAGES[done.min(STAGES.len() - 1)].accent[1], STAGES[done.min(STAGES.len() - 1)].accent[2], 1.0);
        self.story_feat_panel(&FEAT.arriving(t, (-880.0, 0.0)), done, color);
        let recap_open = t > 1.0
            && !crate::story::aftermath::pact_summary(&run.pacts, run, crate::i18n::get()).is_empty();
        if !recap_open {
            sfx(&self.ui, &Sfx { text: "K.O.!", x: 56.0, y: 610.0, size: 104.0, slope: -0.06, fill: GOLD, edge: INK }, t - 0.3);
        }
        self.story_aftermath_dispatch(run, done, t);
        let shown = TALLY.arriving(t - 0.25, (560.0, 0.0));
        if t > 0.25 {
            self.story_panel(&shown, (GOLD, deep(GOLD, 0.65)), |app| {
                tone::halftone(&app.ui, Rect::new(820.0, 58.0, 440.0, 260.0), tone::Dense::Bottom, alpha(INK, 0.25));
            });
            let size = self.fit_size(text::stage_clear(), 34.0, 20.0, 330.0);
            self.ui.text(text::stage_clear(), 1060.0, 112.0, size, INK, Align::Center, true);
            self.ui.text(&text::score_line(run.score), 1060.0, 172.0, 36.0, INK, Align::Center, true);
            if let Some(tally) = run.tally {
                for (row, part) in text::tally_line(&tally).split("   ").enumerate() {
                    self.ui.text(part, 1060.0, 224.0 + row as f32 * 32.0, 21.0, INK, Align::Center, true);
                }
            }
        }
        if t > 0.5 {
            let next = NEXT.arriving(t - 0.5, (640.0, 60.0));
            self.story_panel(&next, (deep(accent, 0.5), INK), |_| ());
            self.comic_place(&next, run.stage_arena(), Focus::on(640.0, 380.0, 1.25), MOONLIT);
            self.story_panel_ink(&next, |app| {
                tone::halftone(&app.ui, Rect::new(760.0, 440.0, 500.0, 206.0), tone::Dense::Bottom, alpha(INK, 0.8));
                let title = text::stage_title(run.stage);
                let size = app.fit_size(title, 40.0, 20.0, 400.0);
                app.ui.text_bold(title, 1226.0, 624.0, size, WHITE, INK, Align::Right);
            });
            Caption { text: tr3("A seguir...", "Next...", "A continuación..."), x: 838.0, y: 350.0, wide: 300.0, size: 19.0 }.draw(&self.ui, t - 0.7);
        }
    }

    fn story_feat_panel(&mut self, panel: &Panel, stage: usize, color: Color) {
        let hero = self.sel.0;
        let clock = self.preview_t;
        self.story_panel(panel, (color, deep(color, 0.25)), |app| {
            if app.journey_still(stage, panel) {
                return;
            }
            tone::sunburst(&app.ui, (420.0, 420.0), 18, if calm() { 0.0 } else { app.ui.t * 0.06 }, alpha(WHITE, 0.25));
            tone::halftone(&app.ui, panel.bounds(), tone::Dense::Bottom, alpha(INK, 0.45));
            app.comic_figure(&Figure { who: hero, pose: WIN, x: 420.0, bottom: 640.0, tall: 500.0, mirror: false, look: Look::Inked(WHITE) }, clock);
        });
    }

    fn story_aftermath_dispatch(&mut self, run: &StoryRun, done: usize, t: f32) {
        if t < 0.8 {
            return;
        }
        let lang = crate::i18n::get();
        let title = crate::story::aftermath::title(lang);
        let words = crate::story::aftermath::boss_last_words(done, lang);
        let reaction = crate::story::aftermath::street_reaction(done, run.pacts.choice(done), run.mercy, lang);
        let pact_summary = crate::story::aftermath::pact_summary(&run.pacts, run, lang);
        let x = 56.0;
        let compact = pact_summary.lines().count() >= 4;
        let y = if compact { 372.0 } else { 392.0 };
        let w = 660.0;
        let text_w = w - 40.0;
        let cap_x = x + 8.0;
        let cap_y = y + 14.0;
        let (cap_size, react_size, pact_size) = if compact { (14.0, 13.0, 13.0) } else { (16.0, 15.0, 14.0) };
        let react_line_h = react_size + 3.0;
        let pact_line_h = pact_size + 2.0;
        let cap_h = caption_height(words, w - 24.0, cap_size, |line| self.ui.measure(line, cap_size, false));
        let reaction_y = cap_y + cap_h + 8.0;
        let reaction_lines = crate::profile::wrap(reaction, text_w, |s| self.ui.measure(s, react_size, false));
        let reaction_h = reaction_lines.len().max(1) as f32 * react_line_h;
        let pact_lines: Vec<String> = if t > 1.0 {
            pact_summary
                .lines()
                .flat_map(|line| crate::profile::wrap(line, text_w - 16.0, |s| self.ui.measure(s, pact_size, false)))
                .collect()
        } else {
            Vec::new()
        };
        let pact_gap = 8.0;
        let pact_title_h = pact_size + 6.0;
        let pact_block_h = if pact_lines.is_empty() { 0.0 } else { pact_gap + pact_title_h + pact_lines.len() as f32 * pact_line_h };
        let h = (reaction_y + reaction_h + pact_block_h - (y - 28.0) + 10.0).max(118.0);
        self.ui.rect(x - 10.0, y - 28.0, w, h, alpha(INK, 0.72));
        self.ui.rect_lines(x - 10.0, y - 28.0, w, h, 2.0, alpha(WHITE, 0.25));
        self.ui.text_bold(title, cap_x, y, 18.0, hex("#ffdd77"), INK, Align::Left);
        Caption { text: words, x: cap_x, y: cap_y, wide: w - 24.0, size: cap_size }.draw(&self.ui, t - 0.9);
        for (i, line) in reaction_lines.iter().enumerate() {
            self.ui.text(line, cap_x, reaction_y + i as f32 * react_line_h, react_size, alpha(WHITE, 0.82), Align::Left, false);
        }
        if !pact_lines.is_empty() {
            let y2 = reaction_y + reaction_h + pact_gap;
            let pact_title = tr3("Escolhas de Pacto:", "Pact Choices:", "Elecciones de Pacto:");
            self.ui.text_bold(pact_title, cap_x, y2, pact_size, hex("#aaddff"), INK, Align::Left);
            for (i, line) in pact_lines.iter().enumerate() {
                self.ui.text(line, x + 24.0, y2 + pact_title_h + i as f32 * pact_line_h, pact_size, WHITE, Align::Left, false);
            }
        }
    }

    pub(crate) fn story_defeat_page(&mut self, run: &StoryRun, accent: Color, t: f32) {
        let t = settled(t);
        self.story_paper(accent, text::stage_title(run.stage), &format!("{}/{}", run.stage + 1, run.stage_count()));
        let zoom = 1.5 - 0.12 * crate::comic::ease_out(t / 5.0);
        let (hero, clock) = (self.sel.0, self.preview_t);
        self.story_panel(&FALL, (COLD, INK), |_| ());
        self.comic_place(&FALL, run.stage_arena(), Focus::on(640.0, 430.0, zoom), COLD);
        self.story_panel_ink(&FALL, |app| {
            let fall = if calm() { 0.3 } else { app.ui.t };
            for i in 0..46 {
                let seed = i as f32;
                let x = crate::comic::hash(seed) * 1500.0 - 60.0;
                let y = (crate::comic::hash(seed + 5.0) + fall * (1.3 + crate::comic::hash(seed + 9.0))).fract() * 720.0 - 60.0;
                draw_line(app.ui.x(x), app.ui.y(y), app.ui.x(x - 16.0), app.ui.y(y + 58.0), 1.6 * app.ui.s, alpha(MOONLIT, 0.6));
            }
            tone::halftone(&app.ui, Rect::new(28.0, 300.0, 1224.0, 346.0), tone::Dense::Bottom, alpha(INK, 0.85));
            app.comic_figure(&Figure { who: hero, pose: LYING, x: 860.0, bottom: 470.0, tall: 330.0, mirror: false, look: Look::Inked(MOONLIT) }, clock);
        });
        let headline = if run.can_continue() { text::knocked_out() } else { text::game_over() };
        let size = self.fit_size(headline, 82.0, 40.0, 640.0);
        sfx(&self.ui, &Sfx { text: headline, x: 58.0, y: 190.0, size, slope: -0.03, fill: WHITE, edge: INK }, t - 0.15);
        let credits = if run.can_continue() { format!("{} · {}", text::score_line(run.score), text::credits_line(run.credits)) } else { text::score_line(run.score) };
        Caption { text: &credits, x: 62.0, y: 232.0, wide: 560.0, size: 22.0 }.draw(&self.ui, t - 0.6);
        let lang = crate::i18n::get();
        let taunt = crate::story::aftermath::defeat_taunt(run.stage, lang);
        let taunt_title = crate::story::aftermath::title(lang);
        self.ui.text_bold(taunt_title, 64.0, 520.0, 18.0, hex("#ff8a80"), INK, Align::Left);
        Caption { text: taunt, x: 62.0, y: 532.0, wide: 560.0, size: 20.0 }.draw(&self.ui, t - 0.7);
        Caption { text: crate::story::tips::of(run.stage), x: 700.0, y: 566.0, wide: 520.0, size: 20.0 }.draw(&self.ui, t - 0.9);
    }
}

#[cfg(test)]
mod tests {
    use super::caption_height;

    fn measure(s: &str) -> f32 {
        s.chars().count() as f32 * 8.0
    }

    #[test]
    fn caption_height_grows_for_wrapped_boss_words() {
        let short = caption_height("short", 400.0, 16.0, measure);
        let long = caption_height(
            "The harbor was only the gate... the one who owns these streets heard your name.",
            220.0,
            16.0,
            measure,
        );
        assert!(long > short);
        assert!(long >= 16.0 * 1.22 * 3.0);
    }

    #[test]
    fn caption_height_reserves_space_for_single_line() {
        let h = caption_height("ok", 400.0, 16.0, measure);
        assert!(h > 16.0);
    }
}
