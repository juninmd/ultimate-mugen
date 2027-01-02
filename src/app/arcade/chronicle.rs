use super::{App, Screen};
use crate::app::menu_return;
use crate::gfx::*;
use crate::ui::*;

#[path = "chronicle_list.rs"]
mod chronicle_list;
#[path = "throne_speech.rs"]
mod throne_speech;
#[path = "throne_speech_draw.rs"]
mod throne_speech_draw;

pub(crate) const ARCADE_CHRONICLE: u8 = 220;
pub(super) const HOLD: f32 = 0.35;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ArcadeBout {
    pub foe: usize,
    pub won: bool,
    pub boss: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct RunLog {
    pub bouts: Vec<ArcadeBout>,
    pub next_menu: bool,
    pub continues: u8,
    pub rival_won: bool,
    pub legacy: u8,
    pub speech_done: bool,
    pub speech_pick: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ChronicleNext {
    Select,
    Menu,
}

pub(crate) fn rows(record: &[ArcadeBout]) -> (usize, usize) {
    let wins = record.iter().filter(|b| b.won).count();
    let losses = record.len().saturating_sub(wins);
    (wins, losses)
}

pub(crate) fn cleared(record: &[ArcadeBout]) -> bool {
    record.last().is_some_and(|b| b.won && b.boss)
}

impl App {
    pub(crate) fn arcade_record_bout(&mut self, won: bool) {
        let Some(run) = self.arcade.as_mut() else { return; };
        let Some(&foe) = run.ladder.get(run.index) else { return; };
        let boss = run.boss == Some(foe);
        if run.chronicle.bouts.last().is_some_and(|b| b.foe == foe && b.won == won && b.boss == boss) {
            return;
        }
        if !won {
            run.chronicle.continues = run.chronicle.continues.saturating_add(1);
        }
        run.chronicle.bouts.push(ArcadeBout { foe, won, boss });
    }

    pub(crate) fn arcade_show_chronicle(&mut self, next: ChronicleNext) -> bool {
        let Some(run) = self.arcade.as_mut() else { return false; };
        if run.chronicle.bouts.is_empty() { return false; }
        run.chronicle.next_menu = matches!(next, ChronicleNext::Menu);
        let due = throne_speech::due(&run.chronicle.bouts, run.chronicle.legacy, run.chronicle.speech_done);
        if due && run.chronicle.speech_pick == 0 { run.chronicle.speech_pick = 1; }
        let page = if due { 0 } else { 2 };
        self.screen = Screen::Cutscene { kind: ARCADE_CHRONICLE, page, t: 0.0 };
        true
    }

    pub(crate) fn arcade_chronicle_screen(&mut self, t: f32) {
        let (page, record) = match self.arcade.as_ref() {
            Some(run) => {
                let page = match &self.screen {
                    Screen::Cutscene { page, .. } => *page,
                    _ => 2,
                };
                (page, run.chronicle.bouts.clone())
            }
            None => { self.arcade_chronicle_done(); return; }
        };
        if page == 2 || !throne_speech::due(&record, self.arcade.as_ref().map(|r| r.chronicle.legacy).unwrap_or(0), self.arcade.as_ref().map(|r| r.chronicle.speech_done).unwrap_or(true)) && page == 0 && self.arcade.as_ref().is_some_and(|r| r.chronicle.legacy != 0 || r.chronicle.speech_done) {
            // fall through to list when not due anymore
        }
        match page {
            0 => self.draw_throne_speech_phase(t),
            1 => self.draw_throne_legacy_phase(t),
            _ => self.draw_chronicle_list(t),
        }
    }

    fn throne_names(&self) -> (usize, String, String, Color) {
        let hero = self.sel.0;
        let hero_name = self.reg.chars.get(hero).map(|c| c.name.to_uppercase()).unwrap_or_default();
        let hero_col = self.reg.chars.get(hero).map(|c| rgb(c.color)).unwrap_or(WHITE);
        let boss = self.arcade.as_ref().and_then(|r| r.boss)
            .or_else(|| self.arcade.as_ref().and_then(|r| r.chronicle.bouts.iter().rev().find(|b| b.boss).map(|b| b.foe)));
        let boss_name = boss.and_then(|b| self.reg.chars.get(b)).map(|c| c.name.to_uppercase()).unwrap_or_default();
        (hero, hero_name, boss_name, hero_col)
    }

    fn draw_throne_speech_phase(&mut self, t: f32) {
        let (hero, hero_name, boss_name, hero_col) = self.throne_names();
        let pick = throne_speech::Legacy::from_u8(self.arcade.as_ref().map(|r| r.chronicle.speech_pick).unwrap_or(1));
        let pick = if pick == throne_speech::Legacy::None { throne_speech::Legacy::Oathkeeper } else { pick };
        self.draw_throne_speech_choice(hero, &hero_name, hero_col, &boss_name, pick, t);
        if t > HOLD {
            if self.c.pressed(crate::controls::nav::LEFT | crate::controls::nav::RIGHT) {
                if let Some(run) = self.arcade.as_mut() {
                    run.chronicle.speech_pick = if run.chronicle.speech_pick == 2 { 1 } else { 2 };
                }
            }
            let confirm = self.c.pressed(crate::controls::nav::OK | crate::controls::nav::START) || self.tap_any();
            if confirm {
                if let Some(run) = self.arcade.as_mut() {
                    let p = if run.chronicle.speech_pick == 0 { 1 } else { run.chronicle.speech_pick };
                    run.chronicle.legacy = p;
                    run.chronicle.speech_done = true;
                }
                self.screen = Screen::Cutscene { kind: ARCADE_CHRONICLE, page: 1, t: 0.0 };
                return;
            }
        }
        self.screen = Screen::Cutscene { kind: ARCADE_CHRONICLE, page: 0, t: t + 1.0 / 60.0 };
    }

    fn draw_throne_legacy_phase(&mut self, t: f32) {
        let (hero, hero_name, _boss, hero_col) = self.throne_names();
        let legacy = throne_speech::Legacy::from_u8(self.arcade.as_ref().map(|r| r.chronicle.legacy).unwrap_or(0));
        self.draw_throne_speech_legacy(hero, &hero_name, hero_col, legacy, t);
        let adv = t > HOLD
            && (self.c.pressed(crate::controls::nav::OK | crate::controls::nav::START | crate::controls::nav::BACK)
                || self.tap_any());
        if adv {
            self.screen = Screen::Cutscene { kind: ARCADE_CHRONICLE, page: 2, t: 0.0 };
        } else {
            self.screen = Screen::Cutscene { kind: ARCADE_CHRONICLE, page: 1, t: t + 1.0 / 60.0 };
        }
    }

    pub(crate) fn arcade_chronicle_done(&mut self) {
        let next_menu = self.arcade.as_ref().is_some_and(|r| r.chronicle.next_menu);
        if next_menu {
            self.arcade_end_run();
            self.screen = Screen::Menu { cur: menu_return::slot() };
        } else {
            let screen = self.arcade_return_to_select();
            self.screen = screen;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{cleared, rows, ArcadeBout};

    fn bout(foe: usize, won: bool, boss: bool) -> ArcadeBout {
        ArcadeBout { foe, won, boss }
    }

    #[test]
    fn rows_count_wins_and_losses() {
        let record = vec![bout(1, true, false), bout(2, false, false), bout(3, true, true)];
        assert_eq!(rows(&record), (2, 1));
    }

    #[test]
    fn cleared_only_when_last_bout_is_a_won_boss() {
        assert!(cleared(&[bout(1, true, false), bout(9, true, true)]));
        assert!(!cleared(&[bout(1, true, false), bout(9, false, true)]));
        assert!(!cleared(&[bout(1, true, false)]));
        assert!(!cleared(&[]));
    }

    #[test]
    fn speech_not_due_for_fallen_run() {
        let fallen = vec![bout(1, true, false), bout(9, false, true)];
        assert!(!super::throne_speech::due(&fallen, 0, false));
    }
}
