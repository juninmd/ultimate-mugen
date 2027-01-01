use crate::app::{App, Mode, Screen};
use crate::controls::nav;
use crate::gfx::*;
use crate::i18n::tr3;
use crate::story::checkpoint::Checkpoint;
use crate::story::{text, StoryRun};
use crate::ui::*;

impl App {
    pub(crate) fn story_begin(&mut self, me: usize) {
        let seed = crate::app::fight_seed::fresh_seed();
        self.enter_story(
            me,
            StoryRun {
                seed,
                ..StoryRun::default()
            },
        );
    }

    fn enter_story(&mut self, me: usize, run: StoryRun) {
        self.story = Some(run);
        self.survival = None;
        self.arcade = None;
        self.sel.0 = me;
        self.ending_shown = false;
        self.story_prepare_fight();
        self.screen = Screen::Story { t: 0.0 };
    }

    pub(crate) fn open_story_checkpoint(&mut self) -> bool {
        let Some(checkpoint) = Checkpoint::load() else {
            return false;
        };
        let Some(hero) = self
            .reg
            .chars
            .iter()
            .position(|entry| entry.key == checkpoint.hero_key() && !entry.broken.get())
        else {
            return false;
        };
        self.go(Screen::StoryCheckpoint {
            checkpoint,
            hero,
            cur: 0,
        });
        true
    }

    pub(crate) fn story_checkpoint_menu(&mut self) {
        let (checkpoint, hero, cur) = match &self.screen {
            Screen::StoryCheckpoint { checkpoint, hero, cur } => (checkpoint.clone(), *hero, *cur),
            _ => return,
        };
        let Some(run) = checkpoint.restore() else {
            self.go(Screen::Menu { cur: 0 });
            return;
        };
        let mut cur = cur.min(2);
        let palette = checkpoint.palette();
        if self.c.pressed(nav::BACK) {
            self.go(Screen::Menu { cur: 0 });
            return;
        }
        if self.c.pressed(nav::LEFT) {
            cur = cur.saturating_sub(1);
            self.audio.sfx("select");
        }
        if self.c.pressed(nav::RIGHT) {
            cur = (cur + 1).min(2);
            self.audio.sfx("select");
        }
        crate::screen_art::ScreenArt::Story.background(&self.ui);
        let accent = hex("#bb80f0");
        self.ui
            .adapted_glass(220.0, 150.0, 840.0, 480.0, accent, 1.0);
        self.ui.text_bold(
            tr3("História", "Story", "Historia"),
            640.0,
            222.0,
            42.0,
            WHITE,
            BLACK,
            Align::Center,
        );
        self.ui.text(
            &self.reg.chars[hero].name,
            640.0,
            276.0,
            28.0,
            accent,
            Align::Center,
            true,
        );
        self.ui.text(
            text::stage_title(run.stage),
            640.0,
            322.0,
            24.0,
            WHITE,
            Align::Center,
            true,
        );
        self.ui.text(
            &text::score_line(run.score),
            640.0,
            364.0,
            19.0,
            WHITE,
            Align::Center,
            false,
        );
        self.ui.text(
            &text::credits_line(run.credits),
            640.0,
            396.0,
            19.0,
            WHITE,
            Align::Center,
            false,
        );
        let opts = [
            tr3("Retomar", "Resume", "Continuar"),
            tr3("Capítulos", "Chapters", "Capítulos"),
            tr3("Nova campanha", "New campaign", "Nueva campaña"),
        ];
        let xs = [250.0, 520.0, 790.0];
        let mut tapped = None;
        for (i, label) in opts.iter().enumerate() {
            if self.story_checkpoint_option(xs[i], 240.0, label, cur == i as u8, accent) {
                tapped = Some(i as u8);
            }
        }
        let confirm = self.c.pressed(nav::OK | nav::START);
        if let Some(i) = tapped {
            cur = i;
        }
        self.screen = Screen::StoryCheckpoint {
            checkpoint: checkpoint.clone(),
            hero,
            cur,
        };
        if tapped.is_none() && !confirm {
            return;
        }
        self.audio.sfx("confirm");
        match cur {
            0 => {
                self.set_mode(Mode::Story);
                self.pal[0] = palette;
                self.enter_story(hero, run);
            }
            1 => {
                self.go(Screen::StoryCodex {
                    checkpoint,
                    hero,
                    cur: 0,
                });
            }
            _ => {
                self.set_mode(Mode::Story);
                self.go(Screen::Select {
                    cur: [self.sel.0, self.sel.1],
                    picking: 0,
                    picked: [None, None],
                });
            }
        }
    }

    fn story_checkpoint_option(
        &self,
        x: f32,
        w: f32,
        label: &str,
        selected: bool,
        accent: Color,
    ) -> bool {
        let (y, h) = (470.0, 66.0);
        let active = selected || self.hover_rect(x, y, w, h);
        self.ui.adapted_plate(x, y, w, h, active.then_some(accent));
        self.ui.text(
            label,
            x + w * 0.5,
            y + 41.0,
            24.0,
            WHITE,
            Align::Center,
            true,
        );
        self.tapped_in(x, y, w, h)
    }
}
