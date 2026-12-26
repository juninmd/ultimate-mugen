use super::{App, Screen, Team};
use crate::boss::{is_final_boss, FINAL_BOSSES};

pub(crate) const BOSS_PICK: u8 = 9;

impl App {
    fn bare_id(&self, index: usize) -> &str {
        self.reg.chars[index].id.trim_start_matches("umf:")
    }

    pub(crate) fn final_bosses(&self, me: usize, mate: Option<usize>) -> Vec<usize> {
        let mut found: Vec<usize> = (0..self.reg.chars.len())
            .filter(|&i| i != me && Some(i) != mate && !self.reg.chars[i].broken.get() && is_final_boss(self.bare_id(i), self.reg.chars[i].boss))
            .collect();
        found.sort_by_key(|&i| FINAL_BOSSES.iter().position(|&id| id == self.bare_id(i)).unwrap_or(FINAL_BOSSES.len()));
        found
    }

    pub(crate) fn main_villain(&self, bosses: &[usize]) -> Option<usize> {
        self.boss_idx().filter(|boss| bosses.contains(boss)).or(bosses.first().copied())
    }

    pub(crate) fn arcade_start(&mut self, me: usize, mate: Option<usize>) {
        self.arcade = None;
        self.sel.0 = me;
        let bosses = self.final_bosses(me, mate);
        let villain = self.main_villain(&bosses);
        let routed = crate::route::load_route(&self.player_char_id()).is_some();
        match villain {
            Some(boss) if bosses.len() > 1 && !routed => {
                self.team = mate.map(|mate| Team::new(vec![me, mate], vec![boss], true));
                let page = bosses.iter().position(|&i| i == boss).unwrap_or(0);
                self.screen = Screen::Cutscene { kind: BOSS_PICK, page, t: 0.0 };
            }
            _ => self.arcade_climb(me, mate, villain),
        }
    }

    pub(crate) fn boss_pick_mate(&self) -> Option<usize> {
        self.team.as_ref().and_then(|team| team.members[0].get(1).copied())
    }

    pub(crate) fn leave_boss_pick(&mut self) {
        let mate = self.boss_pick_mate();
        self.team = None;
        self.screen = Screen::Select { cur: [self.sel.0, mate.unwrap_or(self.sel.1)], picking: 0, picked: [None, None] };
    }
}
