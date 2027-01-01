use super::{App, Screen};
use crate::app::Mode;
use crate::controls::nav;
use crate::gfx::*;
use crate::ui::rgb;

pub(crate) const DEFEAT_WORD: u8 = 223;
const HOLD: f32 = 0.35;
pub(super) const AUTO: f32 = 6.5;

#[path = "defeat_word_draw.rs"]
mod draw;
#[path = "defeat_word_panels.rs"]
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
        let word = crate::modes::defeat_word::compose(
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
    kind == DEFEAT_WORD
}

impl App {
    pub(in crate::app) fn start_defeat_word(&mut self, winner: usize, cur: usize) -> bool {
        if self.mode != Mode::Arcade || self.replaying.is_some() || winner == 0 {
            return false;
        }
        let Some(run) = self.arcade.as_mut() else {
            return false;
        };
        if !crate::modes::defeat_word::due(run.defeat_word_rung, run.index, run.ladder.len()) {
            return false;
        }
        run.defeat_word_rung = Some(run.index);
        run.defeat_word_resume = Some(cur);
        self.audio.stop_music();
        self.screen = Screen::Cutscene {
            kind: DEFEAT_WORD,
            page: 0,
            t: 0.0,
        };
        true
    }

    pub(crate) fn defeat_word_screen(&mut self, t: f32) {
        let Some((foe, boss, index, total)) = self.arcade.as_ref().and_then(|run| {
            let foe = *run.ladder.get(run.index)?;
            let boss =
                run.boss == Some(foe) || crate::boss::profile(&self.reg.chars[foe].id).is_some();
            Some((foe, boss, run.index, run.ladder.len()))
        }) else {
            self.defeat_word_done();
            return;
        };
        let hero = self.sel.0;
        let card = Card::new(self, hero, foe, boss, index, total);
        let t = t + get_frame_time();
        self.draw_defeat_word(&card, t);
        let ready = t > HOLD;
        let advance = ready
            && (self.c.pressed(nav::OK | nav::START | nav::BACK)
                || self.tap_any()
                || is_key_pressed(KeyCode::Space));
        if advance || t > AUTO {
            self.audio.sfx("select");
            self.defeat_word_done();
            return;
        }
        self.screen = Screen::Cutscene {
            kind: DEFEAT_WORD,
            page: 0,
            t,
        };
    }

    pub(crate) fn defeat_word_done(&mut self) {
        let Some(cur) = self
            .arcade
            .as_mut()
            .and_then(|run| run.defeat_word_resume.take())
        else {
            return;
        };
        self.screen = Screen::Results { winner: 1, cur };
    }
}

#[cfg(test)]
mod tests {
    use super::{is, DEFEAT_WORD};
    use crate::app::arcade::{boss_intro, chronicle, destiny, victory_word};

    #[test]
    fn defeat_word_kind_is_distinct_from_other_arcade_cards() {
        assert_eq!(DEFEAT_WORD, 223);
        assert!(is(DEFEAT_WORD));
        for kind in [0, 1, 2, 5, 10, 21, 24, 66, 68, 220, 221, 222, 255] {
            assert!(!is(kind));
        }
        assert!(!boss_intro::is(DEFEAT_WORD));
        assert_ne!(chronicle::ARCADE_CHRONICLE, DEFEAT_WORD);
        assert!(!destiny::is(DEFEAT_WORD));
        assert!(!victory_word::is(DEFEAT_WORD));
    }
}
