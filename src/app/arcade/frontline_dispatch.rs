use super::{App, Screen};
use crate::app::Mode;
use crate::controls::nav;
use crate::gfx::*;
use crate::ui::rgb;

pub(crate) const FRONTLINE_DISPATCH: u8 = 225;
const HOLD: f32 = 0.35;
pub(super) const AUTO: f32 = 5.5;

#[path = "frontline_dispatch_draw.rs"]
mod draw;
#[path = "frontline_dispatch_panels.rs"]
mod panels;

struct Card {
    hero: usize,
    foe: usize,
    hero_name: String,
    foe_name: String,
    hero_color: Color,
    foe_color: Color,
    line: String,
    threat: String,
    index: usize,
    total: usize,
}

impl Card {
    fn new(app: &App, hero: usize, foe: usize, index: usize, total: usize) -> Self {
        let hero_entry = &app.reg.chars[hero];
        let foe_entry = &app.reg.chars[foe];
        let word = crate::modes::frontline_dispatch::compose(
            &hero_entry.id,
            &hero_entry.name,
            &foe_entry.name,
            index,
            total,
        );
        Self {
            hero,
            foe,
            hero_name: hero_entry.name.clone(),
            foe_name: foe_entry.name.clone(),
            hero_color: rgb(hero_entry.color),
            foe_color: rgb(foe_entry.color),
            line: word.line,
            threat: word.threat,
            index,
            total,
        }
    }
}

pub(crate) fn is(kind: u8) -> bool {
    kind == FRONTLINE_DISPATCH
}

impl App {
    pub(in crate::app) fn start_frontline_dispatch(
        &mut self,
        index: usize,
        is_boss: bool,
        _boss_count: usize,
    ) -> bool {
        if self.mode != Mode::Arcade || self.replaying.is_some() {
            return false;
        }
        let Some(run) = self.arcade.as_mut() else {
            return false;
        };
        if !crate::modes::frontline_dispatch::due(run.dispatch_rung, index, run.ladder.len(), is_boss) {
            return false;
        }
        run.dispatch_rung = Some(index);
        self.audio.stop_music();
        self.screen = Screen::Cutscene {
            kind: FRONTLINE_DISPATCH,
            page: 0,
            t: 0.0,
        };
        true
    }

    pub(crate) fn frontline_dispatch_screen(&mut self, t: f32) {
        let Some((foe, index, total)) = self.arcade.as_ref().and_then(|run| {
            let foe = *run.ladder.get(run.index)?;
            Some((foe, run.index, run.ladder.len()))
        }) else {
            self.frontline_dispatch_done();
            return;
        };
        let hero = self.sel.0;
        let card = Card::new(self, hero, foe, index, total);
        let t = t + get_frame_time();
        self.draw_frontline_dispatch(&card, t);
        let ready = t > HOLD;
        let advance = ready
            && (self.c.pressed(nav::OK | nav::START | nav::BACK)
                || self.tap_any()
                || is_key_pressed(KeyCode::Space));
        if advance || t > AUTO {
            self.audio.sfx("select");
            self.frontline_dispatch_done();
            return;
        }
        self.screen = Screen::Cutscene {
            kind: FRONTLINE_DISPATCH,
            page: 0,
            t,
        };
    }

    pub(crate) fn frontline_dispatch_done(&mut self) {
        let Some((index, is_boss, boss_count)) = self.arcade.as_ref().map(|run| {
            let boss = run.boss;
            let foe = run.ladder.get(run.index).copied().unwrap_or(self.sel.1);
            let is_boss = Some(foe) == boss;
            let boss_count = if is_boss {
                run.ladder[..=run.index]
                    .iter()
                    .filter(|&&x| Some(x) == boss)
                    .count()
            } else {
                0
            };
            (run.index, is_boss, boss_count)
        }) else {
            return;
        };
        self.continue_arcade_fight_after_dispatch(index, is_boss, boss_count);
    }

    pub(crate) fn continue_arcade_fight_after_dispatch(
        &mut self,
        index: usize,
        is_boss: bool,
        _boss_count: usize,
    ) {
        self.screen = if is_boss {
            Screen::Cutscene {
                kind: super::boss_intro::BOSS_INTRO,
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
}

#[cfg(test)]
mod tests {
    use super::{is, FRONTLINE_DISPATCH};
    use crate::app::arcade::{boss_intro, chronicle, defeat_word, destiny, victory_word};

    #[test]
    fn frontline_dispatch_kind_is_distinct_from_other_arcade_cards() {
        assert_eq!(FRONTLINE_DISPATCH, 225);
        assert!(is(FRONTLINE_DISPATCH));
        for kind in [0, 1, 2, 5, 10, 21, 24, 66, 68, 220, 221, 222, 223, 224, 255] {
            assert!(!is(kind));
        }
        assert!(!boss_intro::is(FRONTLINE_DISPATCH));
        assert_ne!(chronicle::ARCADE_CHRONICLE, FRONTLINE_DISPATCH);
        assert!(!destiny::is(FRONTLINE_DISPATCH));
        assert!(!victory_word::is(FRONTLINE_DISPATCH));
        assert!(!defeat_word::is(FRONTLINE_DISPATCH));
    }
}
