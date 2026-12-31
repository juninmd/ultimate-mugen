#[path = "story/advance.rs"]
mod advance;
#[path = "story/bonus.rs"]
mod bonus;
mod boss_chapter;
#[path = "story/boss_profile.rs"]
mod boss_profile;
#[path = "story/clear_preview.rs"]
mod clear_preview;
#[path = "story/decision_snapshot.rs"]
mod decision_snapshot;
#[path = "story/epilogue.rs"]
mod epilogue;
#[path = "story/epilogue_draw.rs"]
mod epilogue_draw;
#[path = "story/epilogue_text.rs"]
mod epilogue_text;
#[path = "story/helper.rs"]
mod helper;
#[path = "story/hud.rs"]
mod hud;
#[path = "story/pact_witness.rs"]
mod pact_witness;
#[path = "story/pages.rs"]
mod pages;
#[path = "story/stage_card.rs"]
mod stage_card;
#[path = "story/street_events.rs"]
mod street_events;
#[path = "story/street_hint.rs"]
mod street_hint;
#[path = "story/street_talk.rs"]
mod street_talk;

use crate::app::{App, Mode, Screen, Team};
use crate::session::Session;
use crate::story::{text, Next, Phase, StoryRun};

pub(super) const BOSS_LIFE_FACTOR: f32 = 1.5;
pub(super) const BOSS_ATTACK_FACTOR: f32 = 1.1;
pub(super) const FOE_START_LANES: [f32; 4] = [-14.0, 12.0, -2.0, 18.0];

fn story_scroll(sess: &mut Session, def: &crate::story::StageDef, fight: usize) {
    let Some(strip) = crate::stages::story_strip(def.arena) else {
        return;
    };
    let center = crate::story::fight_center(def, fight);
    let span = crate::story::strip_span(def);
    if let crate::stages::StageArt::Illustrated {
        image,
        span: art_span,
        ..
    } = &mut sess.stage.art
    {
        *image = strip;
        *art_span = span;
    } else {
        return;
    }
    let stage = &mut sess.m.stage;
    stage.bound_left = center - crate::story::FIGHT_HALF_RANGE;
    stage.bound_right = center + crate::story::FIGHT_HALF_RANGE;
    stage.start_x = center;
    stage.p1x = center + sess.stage.info.p1x;
    stage.p2x = center + sess.stage.info.p2x;
    sess.m.lanes.target_x = center;
    sess.m.lanes.bound_span = crate::story::FIGHT_HALF_RANGE;
    sess.m.camera.x = center;
    for fighter in sess.m.fighters.iter_mut().filter(|f| !f.is_helper) {
        fighter.pos.x += center;
    }
}

#[path = "story/checkpoint_menu.rs"]
mod checkpoint_menu;
impl App {
    pub(super) fn story_char(&self, id: &str) -> Option<usize> {
        self.story_original(id)
            .or_else(|| self.reg.stand_in(id, self.sel.0))
    }

    fn story_original(&self, id: &str) -> Option<usize> {
        (0..self.reg.chars.len()).find(|&i| {
            let entry = &self.reg.chars[i];
            entry.id.strip_prefix("umf:").unwrap_or(&entry.id) == id && !entry.broken.get()
        })
    }

    pub(super) fn story_foes(&self, run: &StoryRun) -> Vec<usize> {
        let player = self.player_char_id();
        run.foes(&player)
            .into_iter()
            .filter_map(|id| self.story_char(id))
            .chain(self.nemesis_on_the_street(run))
            .collect()
    }

    pub(crate) fn story_enabled(&self) -> bool {
        self.settings.story_enabled && crate::story::active_script().campaign.enabled
    }

    pub(crate) fn story_prepare_fight(&mut self) {
        let Some(run) = self.story.clone() else {
            return;
        };
        self.nemesis_picks_a_corner();
        self.story_prefetch_stage();
        let foes = self.story_foes(&run);
        let Some(&first) = foes.first() else { return };
        let me = self.sel.0;
        let arena = run.stage_arena();
        crate::stages::want_story_strip(arena);
        self.sel.1 = first;
        self.sel.2 = self
            .reg
            .stages
            .iter()
            .position(|s| s.id.contains(arena))
            .unwrap_or(self.sel.2);
        self.story_assemble_team(&run, me, foes);
        self.session = None;
    }

    fn story_fight_score(&self) -> i64 {
        self.session
            .as_ref()
            .map(|s| {
                s.m.fighters
                    .iter()
                    .filter(|f| !f.is_helper && f.side == 0)
                    .map(|f| f.score_total as i64)
                    .sum()
            })
            .unwrap_or(0)
    }

    fn story_remaining_life(&self) -> f32 {
        self.session
            .as_ref()
            .and_then(|s| s.m.fighters.iter().find(|f| !f.is_helper && f.side == 0))
            .map(|f| {
                if f.life_max > 0.0 {
                    f.life / f.life_max
                } else {
                    1.0
                }
            })
            .unwrap_or(1.0)
    }

    pub(crate) fn story_win(&mut self) {
        if self.nemesis_falls_in_the_street() || self.story_bonus_begin() {
            return;
        }
        let gained = self.story_fight_score() + self.story_bonus_reward();
        let remaining = self.story_remaining_life();
        let next = {
            let Some(run) = self.story.as_mut() else {
                return;
            };
            let next = run.won_fight(gained, remaining);
            crate::story::checkpoint::record(
                next,
                run,
                &self.reg.chars[self.sel.0].key,
                self.pal[0],
            );
            next
        };
        match next {
            Next::Wave
                if !self
                    .story
                    .as_ref()
                    .is_some_and(crate::story::prefight::pending) =>
            {
                if self.story_maybe_boss_chapter() {
                    return;
                }
                if self.story_advance_in_place() {
                    self.screen = Screen::Fight;
                } else {
                    self.audio.stop_music();
                    self.story_prepare_fight();
                    self.screen = Screen::Vs { t: 1.8, step: 0 };
                }
            }
            _ => {
                if matches!(next, Next::Finished)
                    && self
                        .boss_progression
                        .on_story_clear(crate::boss::BossProgression::story_reward(&self.reg.chars))
                        .is_some()
                {
                    self.audio.sfx("unlock");
                }
                self.audio.stop_music();
                self.session = None;
                self.screen = Screen::Story { t: 0.0 };
            }
        }
    }

    pub(crate) fn story_loss(&mut self) {
        let (gained, risen) = (self.story_fight_score(), self.nemesis_rises_in_the_street());
        if let Some(run) = self.story.as_mut() {
            run.lost_fight(gained);
        }
        self.audio.stop_music();
        self.session = None;
        self.screen = if risen {
            crate::app::nemesis::RISE_PAGE
        } else {
            Screen::Story { t: 0.0 }
        };
    }

    pub(crate) fn story_level(&self) -> Option<i32> {
        if self.mode != Mode::Story {
            return None;
        }
        self.story.as_ref().map(|run| run.ai_level(self.ai_level))
    }

    pub(crate) fn story_is_playing(&self) -> bool {
        self.mode == Mode::Story && self.story.is_some() && self.replaying.is_none()
    }

    pub(crate) fn story_tune(&self, sess: &mut Session) {
        let Some(run) = self.story.as_ref().filter(|_| self.story_is_playing()) else {
            return;
        };
        sess.m.rounds_to_win = 1;
        let meta = &run.script().campaign;
        let accent = run.stage_accent();
        let (lane_far, lane_near) = run.stage_lanes();
        let def = run.stage_def();
        sess.m.lanes = ume_engine::lane::LaneRules {
            active: true,
            far: lane_far,
            near: lane_near,
            show_foe_hud: run.is_boss_fight(),
            target_x: 0.0,
            bound_span: 0.0,
            gate: false,
        };
        sess.team = None;
        story_scroll(sess, def, run.fight_index());
        crate::story::objects::spawn_stage(&mut sess.m, def, run.fight_index());
        sess.set_street_events(Some(self.story_events(run, false)));
        for (slot, fighter) in sess
            .m
            .fighters
            .iter_mut()
            .filter(|f| !f.is_helper && f.side == 1)
            .enumerate()
        {
            fighter.lane = FOE_START_LANES[slot % FOE_START_LANES.len()].clamp(lane_far, lane_near);
        }
        let hero_life_max = sess
            .m
            .fighters
            .iter()
            .find(|f| !f.is_helper && f.side == 0)
            .map(|f| f.life_max)
            .unwrap_or(1000.0);
        if !run.is_boss_fight() {
            for fighter in sess
                .m
                .fighters
                .iter_mut()
                .filter(|f| !f.is_helper && f.side == 1)
            {
                let ratio = crate::story::villain_life_ratio(&fighter.def.id);
                fighter.life_max = (hero_life_max * ratio).max(1.0);
                fighter.life = fighter.life_max;
            }
            let label = text::wave_label(run.wave, run.stage_wave_count(), false);
            sess.vfx.banner(
                &text::stage_label(run.stage),
                &format!("{label} · {}", text::go()),
                accent,
            );
            self.nemesis_joining(run).enter(sess);
            return;
        }
        for fighter in sess
            .m
            .fighters
            .iter_mut()
            .filter(|f| !f.is_helper && f.side == 1)
        {
            fighter.life_max *= crate::story::pact::boss_life(run, meta.boss_life_factor);
            fighter.life = fighter.life_max;
            fighter.attack_mul *= meta.boss_attack_factor;
        }
        sess.vfx
            .banner(text::boss_banner(), &self.story_boss_sub(run), accent);
    }

    pub(crate) fn story_jump_to_stage(&mut self, stage: usize) {
        let Some(run) = self.story.as_mut() else {
            return;
        };
        run.stage = stage.min(crate::story::STAGES.len() - 1);
        self.story_prepare_fight();
    }

    pub(crate) fn story_life(&self) -> [f32; 2] {
        self.story
            .as_ref()
            .map(|run| [run.life, 1.0])
            .unwrap_or([1.0, 1.0])
    }

    pub(crate) fn story_quit(&mut self) {
        self.story = None;
        self.session = None;
        self.team = None;
        self.audio.stop_music();
        self.screen = Screen::Menu {
            cur: crate::app::menu_return::slot(),
        };
    }

    pub(crate) fn story_show_intro(&mut self) {
        if let Some(run) = self.story.as_mut() {
            run.phase = Phase::Intro;
        }
        self.screen = Screen::Story { t: 1.0 };
    }

    pub(crate) fn story_resume(&mut self) {
        {
            let Some(run) = self.story.as_mut() else {
                return;
            };
            match run.phase {
                Phase::Defeated if run.can_continue() => run.continue_fight(),
                Phase::Defeated | Phase::Victory => {
                    self.story_quit();
                    return;
                }
                Phase::Cleared => {
                    run.phase = Phase::Intro;
                    self.screen = Screen::Story { t: 0.0 };
                    return;
                }
                Phase::Intro => {}
            }
        }
        if self.story_maybe_boss_chapter() {
            return;
        }
        self.story_prepare_fight();
        self.screen = Screen::Vs { t: 0.0, step: 0 };
    }
}
