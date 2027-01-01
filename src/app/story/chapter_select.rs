use crate::app::{App, Mode, Screen};
use crate::controls::nav;
use crate::gfx::*;
use crate::i18n::tr3;
use crate::story::{branch, text, StoryRun, STAGES};
use crate::ui::*;

impl App {
    pub(crate) fn story_codex_screen(&mut self) {
        let (checkpoint, hero, cur) = match &self.screen {
            Screen::StoryCodex { checkpoint, hero, cur } => (checkpoint.clone(), *hero, *cur),
            _ => return,
        };
        let Some(run) = checkpoint.restore() else { self.go(Screen::Menu { cur: 0 }); return; };
        let cleared = run.stage.clamp(1, STAGES.len());
        let max = cleared - 1;
        let mut cur = cur.min(max);
        if self.c.pressed(nav::BACK) {
            self.go(Screen::StoryCheckpoint { checkpoint, hero, cur: 1 });
            return;
        }
        if self.c.pressed(nav::UP) || self.c.pressed(nav::LEFT) { cur = cur.saturating_sub(1); self.audio.sfx("select"); }
        if self.c.pressed(nav::DOWN) || self.c.pressed(nav::RIGHT) { cur = (cur + 1).min(max); self.audio.sfx("select"); }
        crate::screen_art::ScreenArt::Story.background(&self.ui);
        let accent = hex("#bb80f0");
        self.ui.adapted_glass(70.0, 70.0, 1140.0, 590.0, accent, 1.0);
        self.ui.text_bold(tr3("CÓDICE DE CAPÍTULOS", "CHAPTER CODEX", "CÓDICE DE CAPÍTULOS"), 640.0, 118.0, 40.0, WHITE, BLACK, Align::Center);
        self.ui.text(tr3("Capítulos concluídos — selecione para rever ou rejogar", "Cleared chapters — select to review or replay", "Capítulos completados — selecciona para revisar o rejugar"), 640.0, 152.0, 18.0, hex("#d8d0f0"), Align::Center, false);
        let (list_x, list_y, row_h) = (110.0, 190.0, 74.0);
        for i in 0..cleared {
            let y = list_y + i as f32 * row_h;
            let row_accent = STAGES[i].accent;
            let row_color = Color::new(row_accent[0], row_accent[1], row_accent[2], 1.0);
            self.ui.adapted_plate(list_x, y, 430.0, 62.0, (cur == i).then_some(row_color));
            let label = text::stage_label(i);
            let size = self.fit_size(&label, 24.0, 16.0, 390.0);
            self.ui.text(&label, list_x + 18.0, y + 28.0, size, WHITE, Align::Left, true);
            let sub = text::stage_title(i);
            let sub_size = self.fit_size(sub, 16.0, 12.0, 390.0);
            self.ui.text(sub, list_x + 18.0, y + 50.0, sub_size, alpha(WHITE, 0.75), Align::Left, false);
            if self.tapped_in(list_x, y, 430.0, 62.0) { cur = i; }
        }
        self.story_codex_detail(&run, cur, accent);
        let replay = tr3("Rejogar capítulo", "Replay chapter", "Rejugar capítulo");
        let back = tr3("Voltar", "Back", "Volver");
        let replay_hit = self.story_checkpoint_button(760.0, replay, true, accent);
        let back_hit = self.story_checkpoint_button(980.0, back, false, accent);
        self.screen = Screen::StoryCodex { checkpoint: checkpoint.clone(), hero, cur };
        if back_hit { self.go(Screen::StoryCheckpoint { checkpoint, hero, cur: 1 }); return; }
        if replay_hit || self.c.pressed(nav::OK | nav::START) {
            self.audio.sfx("confirm");
            self.start_story_chapter_replay(&checkpoint, hero, cur);
        }
    }

    fn start_story_chapter_replay(&mut self, checkpoint: &crate::story::checkpoint::Checkpoint, hero: usize, stage: usize) {
        let Some(run) = checkpoint.restore() else { return; };
        let run = prepare_replay(run, stage);
        self.pal[0] = checkpoint.palette();
        self.set_mode(Mode::Story);
        self.story = Some(run);
        self.survival = None;
        self.arcade = None;
        self.sel.0 = hero;
        self.ending_shown = false;
        self.story_prepare_fight();
        self.screen = Screen::Story { t: 0.0 };
    }
}

pub(crate) fn prepare_replay(mut run: StoryRun, stage: usize) -> StoryRun {
    run.stage = stage.min(STAGES.len() - 1);
    run.wave = 0;
    run.phase = crate::story::Phase::Intro;
    run.bonus = false;
    run.epilogue = 0;
    run.mercy = None;
    run.helper = crate::story::HelperPick::Pending;
    run.prefight = 0;
    run.helper_cursor = 0;
    run.tally = None;
    run.briefing = 0;
    run.approach = 0;
    run.chapter_seen = 0;
    run.campfire = 0;
    run.pacts.choices.truncate(stage);
    run.branch_choices.truncate(branch::max_choices(stage));
    run.branch = branch::active_from_choices(stage, &run.branch_choices);
    run
}

#[path = "chapter_select_detail.rs"]
mod chapter_select_detail;

#[cfg(test)]
#[path = "chapter_select_tests.rs"]
mod tests;
