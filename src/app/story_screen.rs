use crate::app::{App, Screen};
use crate::controls::nav;
use crate::gfx::*;
use crate::story::{choice, helper, pact, prefight, text, Phase, StoryRun};
use crate::ui::*;

impl App {
    fn story_mercy_choice(&mut self, run: &StoryRun, accent: Color, t: f32) -> Option<bool> {
        let tapped = self.story_mercy_page(run, accent, t);
        if self.c.pressed(nav::LEFT) {
            return Some(true);
        }
        if self.c.pressed(nav::RIGHT) {
            return Some(false);
        }
        tapped
    }

    fn story_pact_choice(&mut self, run: &StoryRun, t: f32) -> Option<u8> {
        let tapped = self.story_pact_page(run, t);
        if self.c.pressed(nav::LEFT) {
            return Some(0);
        }
        if self.c.pressed(nav::RIGHT) {
            return Some(1);
        }
        tapped
    }

    fn story_helper_backdrop(&mut self, run: &StoryRun, accent: Color, t: f32) {
        crate::screen_art::ScreenArt::Story.background(&self.ui);
        self.ui.motes(40, 1.2);
        let reveal = (t * 2.5).min(1.0);
        self.ui.adapted_glass(-20.0, 230.0, VW + 40.0, 220.0, accent, reveal);
        self.ui.rect(0.0, 230.0, VW * reveal, 3.0, accent);
        self.ui.text(&text::stage_label(run.stage), VW / 2.0, 296.0, 26.0, accent, Align::Center, true);
        self.ui.text_bold(text::stage_title(run.stage), VW / 2.0, 360.0, 56.0, WHITE, BLACK, Align::Center);
        self.ui.text(helper::prompt(), VW / 2.0, 410.0, 20.0, hex("#d8d0f0"), Align::Center, false);
        self.draw_story_helper_pick(run, accent);
    }

    pub(crate) async fn story_screen(&mut self, dt: f32) {
        let Screen::Story { t } = self.screen else { return };
        let Some(run) = self.story.clone() else {
            self.screen = Screen::Menu { cur: crate::app::menu_return::slot() };
            return;
        };
        self.story_epilogue_music(&run, t).await;
        if self.story_epilogue(&run, t, dt) {
            return;
        }
        if self.story_campfire_active() {
            self.story_campfire_page(t, dt);
            return;
        }
        let talking = prefight::pending(&run);
        let briefing = !talking && crate::story::briefing::pending(&run);
        let briefing_choice = briefing && crate::story::briefing::choosing(&run);
        let pacting = !talking && !briefing && pact::pending(&run);
        let choosing_helper = !talking && !briefing && helper::pending(&run);
        let branching = !talking && !briefing && !pacting && !choosing_helper && crate::story::branch::pending(&run);
        let deciding = !talking && (choice::pending(&run) || pacting || choosing_helper || briefing_choice || branching);
        if choosing_helper {
            let confirmed = self.c.pressed(nav::OK | nav::START) && t > 0.35;
            if self.story_helper_input(&run, confirmed) {
                self.save_story_progress();
            }
        }
        let [r, g, b] = run.stage_accent();
        let accent = Color::new(r, g, b, 1.0);
        if choosing_helper {
            self.story_helper_backdrop(&run, accent, t);
        } else if pacting {
            if let Some(side) = self.story_pact_choice(&run, t) {
                self.decide_pact(side);
                return;
            }
        } else if briefing {
            let picked = self.story_briefing_page(&run, accent, t);
            if briefing_choice {
                let choice = picked
                    .or_else(|| if self.c.pressed(nav::LEFT) { Some(1) } else { None })
                    .or_else(|| if self.c.pressed(nav::UP) { Some(2) } else { None })
                    .or_else(|| if self.c.pressed(nav::RIGHT) { Some(3) } else { None });
                if let Some(side) = choice {
                    if let Some(run) = self.story.as_mut() {
                        if let Some(a) = crate::story::briefing::Approach::from_u8(side) {
                            crate::story::briefing::apply(run, a);
                        }
                        run.briefing = crate::story::briefing::PAGES;
                    }
                    self.save_story_progress();
                    self.audio.sfx("confirm");
                    self.screen = Screen::Story { t: 0.0 };
                    return;
                }
            }
        } else if branching {
            let confirmed = self.c.pressed(nav::OK | nav::START) && t > 0.35;
            let road = self
                .story_branch_page(&run, accent, t)
                .or_else(|| if self.c.pressed(nav::LEFT) { Some(0) } else { None })
                .or_else(|| if self.c.pressed(nav::RIGHT) { Some(1) } else { None })
                .or_else(|| confirmed.then_some(0));
            if let Some(road) = road {
                self.decide_branch(road);
                return;
            }
        } else if deciding {
            if let Some(mercy) = self.story_mercy_choice(&run, accent, t) {
                self.decide_mercy(mercy);
                return;
            }
        } else if talking {
            self.story_talk_page(&run, accent, t);
        } else {
            match run.phase {
                Phase::Intro => self.story_intro_page(&run, accent, t),
                Phase::Cleared => self.story_cleared_page(&run, accent, t),
                Phase::Defeated => self.story_defeat_page(&run, accent, t),
                Phase::Victory => self.story_cover_page(&run, accent, t),
            }
        }
        let prompt = match run.phase {
            _ if talking => crate::i18n::tr3("OK para avançar", "OK to advance", "OK para avanzar"),
            _ if briefing && !briefing_choice => crate::i18n::tr3("OK para avançar", "OK to advance", "OK para avanzar"),
            _ if branching => crate::story::branch::hint(),
            Phase::Defeated if run.can_continue() => text::continue_with_credit(),
            Phase::Defeated | Phase::Victory => text::quit_label(),
            _ => text::press_start(),
        };
        let confirmed = self.c.pressed(nav::OK | nav::START) && t > 0.35;
        let advances = !deciding && (self.story_page_prompt(prompt, accent) || confirmed || self.tapped_in(0.0, 0.0, VW, 650.0));
        if talking && advances {
            self.audio.sfx("select");
            if let Some(run) = self.story.as_mut() {
                run.prefight += 1;
            }
            self.save_story_progress();
            self.screen = Screen::Story { t: 0.0 };
            return;
        }
        if briefing && !briefing_choice && advances {
            self.audio.sfx("select");
            if let Some(run) = self.story.as_mut() {
                run.briefing = (run.briefing + 1).min(crate::story::briefing::PAGES - 1);
            }
            self.save_story_progress();
            self.screen = Screen::Story { t: 0.0 };
            return;
        }
        if !talking && !briefing && advances {
            self.audio.sfx("confirm");
            self.story_resume();
            return;
        }
        if self.c.pressed(nav::BACK) || is_key_pressed(KeyCode::Escape) {
            self.story_quit();
            return;
        }
        self.screen = Screen::Story { t: t + dt };
    }

    pub(crate) fn save_story_progress(&self) {
        let Some(run) = self.story.as_ref() else { return };
        let Some(entry) = self.reg.chars.get(self.sel.0) else { return };
        crate::story::checkpoint::record(crate::story::Next::StageCleared, run, &entry.key, self.pal[0]);
    }

    pub(crate) fn decide_pact(&mut self, side: u8) {
        let Some(run) = self.story.as_mut() else { return };
        let stage = run.stage.saturating_sub(1);
        let Some(consequence) = pact::choose(&mut run.pacts, stage, side) else { return };
        run.life = (run.life + consequence.life_delta).clamp(0.0, 1.0);
        run.score += consequence.score_bonus;
        self.save_story_progress();
        self.audio.sfx("confirm");
        self.screen = Screen::Story { t: 0.0 };
    }

    pub(crate) fn decide_branch(&mut self, road: u8) {
        let Some(run) = self.story.as_mut() else { return };
        if crate::story::branch::apply(run, road).is_none() {
            return;
        }
        run.phase = Phase::Intro;
        run.campfire = 0;
        self.save_story_progress();
        self.audio.sfx("confirm");
        self.screen = Screen::Story { t: 0.0 };
    }

    fn decide_mercy(&mut self, mercy: bool) {
        if let Some(run) = self.story.as_mut() {
            run.mercy = Some(mercy);
        }
        self.save_story_progress();
        self.audio.sfx("select");
    }
}
