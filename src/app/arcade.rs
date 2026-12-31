//! Arcade and Story progression: boss ladder, secret villain unlocks, cutscenes and progression.
use crate::app::{App, Screen, Team};
use crate::controls::nav;
use crate::gfx::*;
use crate::ui::*;

mod flow;
mod ladder_bar;
mod pool;
mod route;
mod run;
mod stage;
mod story;
pub(super) mod storyboard;
pub(crate) use ally::ALLY_PICK;
pub(crate) use boss_choice::BOSS_PICK;
pub(crate) use chronicle::ArcadeBout;
use finale::boss_rungs;
pub(crate) use finale::AUDIENCE;
pub(crate) use flow::{
    intro_back_returns_to_select, stage_select_for_mode, versus_back_cancels_arcade,
};
pub(crate) use run::{Ally, ArcadeRun, Hunt};
mod ally;
mod boss_choice;
pub(crate) mod boss_intro;
pub(crate) mod chronicle;
mod court;
pub(crate) mod destiny;
mod dream;
pub(crate) mod fate;
mod fate_overlay;
mod finale;
mod gauntlet;
mod interlude;
mod moments;
pub(crate) mod possession;
pub(crate) mod rivalry;
mod usurper;

impl App {
    pub(crate) fn player_char_id(&self) -> String {
        self.reg
            .chars
            .get(self.sel.0)
            .map(|c| c.id.strip_prefix("umf:").unwrap_or(&c.id).to_string())
            .unwrap_or_default()
    }

    pub(crate) fn boss_idx(&self) -> Option<usize> {
        if let Some(boss) = self
            .arcade
            .as_ref()
            .filter(|_| self.mode == crate::app::Mode::Arcade)
            .and_then(|run| run.boss)
        {
            return Some(boss);
        }
        let player = self.player_char_id();
        let target = self.boss_progression.current_boss_id(&player);
        (0..self.reg.chars.len())
            .find(|&i| {
                let id = self.reg.chars[i]
                    .id
                    .strip_prefix("umf:")
                    .unwrap_or(&self.reg.chars[i].id);
                id == target && !self.reg.chars[i].broken.get()
            })
            .or_else(|| {
                (0..self.reg.chars.len()).find(|&i| {
                    let id = self.reg.chars[i]
                        .id
                        .strip_prefix("umf:")
                        .unwrap_or(&self.reg.chars[i].id);
                    self.reg.chars[i].boss
                        && !id.starts_with("npc_")
                        && !self.reg.chars[i].broken.get()
                })
            })
    }

    pub(crate) fn boss_stage_idx(&self, boss_char_idx: usize) -> usize {
        let id = self.reg.chars[boss_char_idx]
            .id
            .strip_prefix("umf:")
            .unwrap_or(&self.reg.chars[boss_char_idx].id);
        let target_stage = crate::boss::BossProgression::boss_stage(id);
        self.reg
            .stages
            .iter()
            .position(|s| s.id.contains(target_stage))
            .unwrap_or(1)
    }

    pub(crate) fn arcade_return_to_select(&mut self) -> Screen {
        self.replaying = None;
        self.session = None;
        self.team = None;
        self.team_pick.clear();
        self.arcade = None;
        let mut cur_p1 = self.sel.0;
        if let Some(oboro) = (0..self.reg.chars.len()).find(|&i| {
            let id = self.reg.chars[i]
                .id
                .strip_prefix("umf:")
                .unwrap_or(&self.reg.chars[i].id);
            id == "oboro" && self.boss_progression.is_unlocked(id)
        }) {
            if self.boss_progression.clears == 1 {
                self.audio.sfx("unlock");
                cur_p1 = oboro;
                self.sel.0 = oboro;
            }
        }
        self.audio.sfx("select");
        Screen::Select {
            cur: [cur_p1, self.sel.1],
            picking: 0,
            picked: [None, None],
        }
    }

    pub(crate) fn arcade_climb(&mut self, me: usize, mate: Option<usize>, boss: Option<usize>) {
        self.arcade_climb_inner(me, mate, boss, false);
    }

    pub(crate) fn arcade_climb_inner(
        &mut self,
        me: usize,
        mate: Option<usize>,
        boss: Option<usize>,
        gauntlet: bool,
    ) {
        let mut story_stages = None;
        let mut ladder = if gauntlet {
            gauntlet::villain_ladder(&self.reg.chars, me, mate, boss.unwrap_or(me))
        } else {
            let mut pool: Vec<usize> = (0..self.reg.chars.len())
                .filter(|&i| {
                    i != me
                        && Some(i) != mate
                        && !self.reg.chars[i].broken.get()
                        && Some(i) != boss
                        && (!self.reg.chars[i].boss
                            || self.boss_progression.is_unlocked(
                                self.reg.chars[i]
                                    .id
                                    .strip_prefix("umf:")
                                    .unwrap_or(&self.reg.chars[i].id),
                            ))
                })
                .collect();
            let seed = (get_time() * 1000.0) as usize;
            let ll = pool.len().max(1);
            pool.rotate_left(seed % ll);
            pool.sort_by_key(|&i| self.reg.chars[i].mugen as u8);
            if let Some((story_ladder, stages)) = self.story_ladder(me, mate, boss, &pool) {
                story_stages = Some(stages);
                story_ladder
            } else {
                pool.truncate(8);
                pool
            }
        };
        if ladder.is_empty() {
            ladder.push(me);
        }
        if let Some(b) = boss {
            ladder.extend(std::iter::repeat_n(
                b,
                crate::boss::phases(&self.reg.chars[b].id),
            ));
        }
        let routed = (!gauntlet)
            .then(|| self.route_ladder(me, mate, &ladder, boss))
            .flatten();
        let mut route_stages = story_stages;
        let mut route_storyboards = None;
        let has_boss = boss.is_some() && routed.is_none();
        if let Some((route_ladder, stages, storyboards)) = routed {
            ladder = route_ladder;
            route_stages = Some(stages);
            route_storyboards = Some(storyboards);
        }
        if let Some(stages) = route_stages.as_mut() {
            stages.resize(ladder.len(), None);
        }
        self.sel = (me, ladder[0], self.sel.2);
        self.team = mate.map(|m| Team::new(vec![me, m], vec![ladder[0]], true));
        self.team_pal = if mate.is_some() {
            vec![self.side_pal(0), self.side_pal(1)]
        } else {
            vec![]
        };
        self.arcade = Some(
            ArcadeRun::new(ladder, route_stages, route_storyboards)
                .facing(boss)
                .as_gauntlet(gauntlet),
        );
        if !gauntlet {
            self.nemesis_plans_an_ambush();
            self.usurper_takes_the_last_rung();
        }
        self.survival = None;
        self.ending_shown = false;
        if has_boss {
            self.screen = Screen::Cutscene {
                kind: 0,
                page: 0,
                t: 0.0,
            };
        } else if !self.start_route_storyboard_slot(0, storyboard::After::FirstFight) {
            self.begin_arcade_first_fight();
        }
    }

    pub(crate) fn begin_arcade_first_fight(&mut self) {
        let boss = self.boss_idx();
        let (index, opponent, is_boss, boss_count) = match &self.arcade {
            Some(run) => {
                let opponent = run.ladder.get(run.index).copied().unwrap_or(self.sel.1);
                let is_boss = Some(opponent) == boss;
                let boss_count = boss_rungs(&run.ladder, run.index, boss);
                (run.index, opponent, is_boss, boss_count)
            }
            None => (0, self.sel.1, Some(self.sel.1) == boss, 0),
        };
        self.sel.1 = opponent;
        self.sel.2 = self.arcade_stage_for(index, opponent, is_boss, boss_count);
        self.screen = Screen::Vs { t: 0.0, step: 0 };
    }

    pub(crate) fn continue_arcade_fight(&mut self, index: usize, is_boss: bool, boss_count: usize) {
        let finished = index.saturating_sub(1);
        if index > 0
            && self.arcade.as_ref().is_some_and(|r| {
                self.mode == crate::app::Mode::Arcade && r.rivalry_done != Some(finished)
            })
            && self.start_rival_after(
                finished,
                true,
                crate::app::arcade::rivalry::RivalNext::Continue {
                    index,
                    is_boss,
                    boss_count,
                },
            )
        {
            return;
        }
        if self.fate_calls(index, is_boss) {
            return;
        }
        if is_boss && self.possession_turn(boss_count) || self.nemesis_steps_in(is_boss) {
            return;
        }
        if !is_boss && self.tells_an_interlude(index) {
            return;
        }
        if !is_boss && self.story_rival_cue(index) {
            self.screen = Screen::Cutscene {
                kind: 10,
                page: 0,
                t: 0.0,
            };
            return;
        }
        if !is_boss && self.asks_for_an_answer() {
            return;
        }
        self.screen = if is_boss {
            Screen::Cutscene {
                kind: boss_intro::BOSS_INTRO,
                page: 0,
                t: 0.0,
            }
        } else if index == 0 {
            self.begin_arcade_first_fight();
            return;
        } else {
            Screen::Vs { t: 0.0, step: 0 }
        };
    }

    pub(crate) fn draw_boss_toast(&mut self, dt: f32) {
        self.boss_progression.tick_toast(dt);
        if let Some(toast) = &self.boss_progression.toast {
            let (tx, ty, tw, th) = boss_toast_rect();
            self.ui
                .rect(tx, ty, tw, th, Color::new(0.04, 0.02, 0.08, 0.94));
            self.ui.rect_lines(tx, ty, tw, th, 2.0, hex("#ffcc33"));
            self.ui.text_bold(
                &toast.title,
                tx + tw / 2.0,
                ty + 28.0,
                22.0,
                hex("#ffcc33"),
                BLACK,
                Align::Center,
            );
            self.ui.text(
                &toast.subtitle,
                tx + tw / 2.0,
                ty + 54.0,
                16.0,
                WHITE,
                Align::Center,
                false,
            );
            if self
                .c
                .pressed(nav::OK | nav::START | nav::UP | nav::DOWN | nav::LEFT | nav::RIGHT)
            {
                self.boss_progression.toast = None;
            }
        }
    }
}

pub(crate) fn boss_toast_rect() -> (f32, f32, f32, f32) {
    let (tw, th) = (760.0_f32.min(VW - 32.0), 72.0);
    ((VW - tw) / 2.0, 24.0, tw, th)
}

#[cfg(test)]
mod tests {
    #[test]
    fn boss_toast_fits_the_virtual_screen_and_clears_the_first_banner() {
        let (x, y, w, h) = super::boss_toast_rect();
        assert!(
            x >= 0.0 && x + w <= crate::ui::VW,
            "toast must stay on screen: x={x} w={w}"
        );
        assert!(
            y + h < 124.0 - 24.0,
            "toast must end above the first banner row (y={y} h={h})"
        );
    }
}
