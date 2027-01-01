use super::{App, Screen};
use crate::app::Mode;
use crate::controls::nav;
use crate::gfx::*;
use crate::ui::rgb;

pub(crate) const VICTORY_WORD: u8 = 221;
const HOLD: f32 = 0.35;
pub(super) const AUTO: f32 = 6.5;

#[path = "victory_word_draw.rs"]
mod draw;
#[path = "victory_word_panels.rs"]
mod panels;

struct Card {
    hero: usize,
    foe: usize,
    hero_name: String,
    foe_name: String,
    hero_color: Color,
    foe_color: Color,
    line: String,
    reply: String,
    boss: bool,
    index: usize,
    total: usize,
}

impl Card {
    fn new(app: &App, hero: usize, foe: usize, boss: bool, index: usize, total: usize) -> Self {
        let hero_entry = &app.reg.chars[hero];
        let foe_entry = &app.reg.chars[foe];
        let word = crate::modes::victory_word::compose(
            &hero_entry.id,
            &hero_entry.name,
            &foe_entry.id,
            &foe_entry.name,
            boss,
        );
        Self {
            hero,
            foe,
            hero_name: hero_entry.name.clone(),
            foe_name: foe_entry.name.clone(),
            hero_color: rgb(hero_entry.color),
            foe_color: rgb(foe_entry.color),
            line: word.line,
            reply: word.reply,
            boss,
            index,
            total,
        }
    }
}

pub(crate) fn is(kind: u8) -> bool {
    kind == VICTORY_WORD
}

impl App {
    pub(in crate::app) fn start_victory_word(&mut self, cur: usize) -> bool {
        if self.mode != Mode::Arcade || self.replaying.is_some() {
            return false;
        }
        let Some(run) = self.arcade.as_mut() else {
            return false;
        };
        if !crate::modes::victory_word::due(run.word_rung, run.index, run.ladder.len()) {
            return false;
        }
        run.word_rung = Some(run.index);
        run.word_resume = Some(cur);
        self.audio.stop_music();
        self.screen = Screen::Cutscene {
            kind: VICTORY_WORD,
            page: 0,
            t: 0.0,
        };
        true
    }

    pub(crate) fn victory_word_screen(&mut self, t: f32) {
        let Some((foe, boss, index, total)) = self.arcade.as_ref().and_then(|run| {
            let foe = *run.ladder.get(run.index)?;
            let boss =
                run.boss == Some(foe) || crate::boss::profile(&self.reg.chars[foe].id).is_some();
            Some((foe, boss, run.index, run.ladder.len()))
        }) else {
            self.victory_word_done();
            return;
        };
        let hero = self.sel.0;
        let card = Card::new(self, hero, foe, boss, index, total);
        let mut t = t + get_frame_time();
        self.draw_victory_word(&card, t);
        let ready = t > HOLD;
        let advance = ready
            && (self.c.pressed(nav::OK | nav::START | nav::BACK)
                || self.tap_any()
                || is_key_pressed(KeyCode::Space));
        if advance || t > AUTO {
            self.audio.sfx("select");
            self.victory_word_done();
            return;
        }
        self.screen = Screen::Cutscene {
            kind: VICTORY_WORD,
            page: 0,
            t,
        };
    }

    pub(crate) fn victory_word_done(&mut self) {
        let Some(cur) = self.arcade.as_mut().and_then(|run| run.word_resume.take()) else {
            return;
        };
        if self.arcade_progress_after_win(0, cur) {
            return;
        }
        self.screen = Screen::Results { winner: 0, cur };
    }
}

#[cfg(test)]
mod tests {
    use super::{is, VICTORY_WORD};
    use crate::app::arcade::{boss_intro, chronicle, destiny};

    #[test]
    fn victory_word_kind_is_distinct_from_other_arcade_cards() {
        assert_eq!(VICTORY_WORD, 221);
        assert!(is(VICTORY_WORD));
        for kind in [0, 1, 2, 5, 10, 21, 24, 66, 68, 220, 222, 255] {
            assert!(!is(kind));
        }
        assert!(!boss_intro::is(VICTORY_WORD));
        assert_ne!(chronicle::ARCADE_CHRONICLE, VICTORY_WORD);
        assert!(!destiny::is(VICTORY_WORD));
    }
}
