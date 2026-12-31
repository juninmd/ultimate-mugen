use super::{App, Screen, Team};
use crate::boss::{is_final_boss, theft_rank, FINAL_BOSSES};

pub(crate) const BOSS_PICK: u8 = 9;

fn thief<'a>(bosses: impl Iterator<Item = (usize, &'a str)>) -> Option<usize> {
    let ranked = bosses.filter_map(|(index, id)| Some((theft_rank(id)?, index)));
    ranked.min_by_key(|&(rank, _)| rank).map(|(_, index)| index)
}

impl App {
    fn bare_id(&self, index: usize) -> &str {
        self.reg.chars[index].id.trim_start_matches("umf:")
    }

    pub(crate) fn final_bosses(&self, me: usize, mate: Option<usize>) -> Vec<usize> {
        let mut found: Vec<usize> = (0..self.reg.chars.len())
            .filter(|&i| {
                i != me
                    && Some(i) != mate
                    && !self.reg.chars[i].broken.get()
                    && is_final_boss(self.bare_id(i), self.reg.chars[i].boss)
            })
            .collect();
        found.sort_by_key(|&i| {
            FINAL_BOSSES
                .iter()
                .position(|&id| id == self.bare_id(i))
                .unwrap_or(FINAL_BOSSES.len())
        });
        found
    }

    pub(crate) fn main_villain(&self, bosses: &[usize]) -> Option<usize> {
        self.boss_idx()
            .filter(|boss| bosses.contains(boss))
            .or(bosses.first().copied())
    }

    pub(crate) fn body_thief(&self, bosses: &[usize]) -> Option<usize> {
        thief(bosses.iter().map(|&i| (i, self.bare_id(i))))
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
                let page = if self.boss_progression.is_final_gauntlet() {
                    bosses.len()
                } else {
                    bosses.iter().position(|&i| i == boss).unwrap_or(0)
                };
                self.screen = Screen::Cutscene {
                    kind: BOSS_PICK,
                    page,
                    t: 0.0,
                };
            }
            _ if self.boss_progression.is_final_gauntlet() && !routed => {
                self.arcade_gauntlet(me, mate)
            }
            _ => self.arcade_climb(me, mate, villain),
        }
    }

    pub(crate) fn boss_pick_mate(&self) -> Option<usize> {
        self.team
            .as_ref()
            .and_then(|team| team.members[0].get(1).copied())
    }

    pub(crate) fn leave_boss_pick(&mut self) {
        let mate = self.boss_pick_mate();
        self.team = None;
        self.screen = Screen::Select {
            cur: [self.sel.0, mate.unwrap_or(self.sel.1)],
            picking: 0,
            picked: [None, None],
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn thief_among(ids: &[&str]) -> Option<String> {
        thief(ids.iter().copied().enumerate()).map(|index| ids[index].to_string())
    }

    #[test]
    fn somebody_steals_the_body_whoever_the_player_is() {
        assert_eq!(thief_among(&FINAL_BOSSES).as_deref(), Some("oboro"));
        for player in FINAL_BOSSES {
            let rest: Vec<&str> = FINAL_BOSSES
                .into_iter()
                .filter(|&id| id != player)
                .collect();
            let expected = if player == "oboro" { "suzume" } else { "oboro" };
            assert_eq!(
                thief_among(&rest).as_deref(),
                Some(expected),
                "playing as {player}"
            );
        }
    }

    #[test]
    fn a_small_roster_still_has_a_thief_but_a_one_phase_boss_never_is_one() {
        assert_eq!(
            thief_among(&["imported_tyrant", "marlow", "shion"]).as_deref(),
            Some("marlow")
        );
        assert_eq!(thief_among(&["imported_tyrant"]), None);
        assert_eq!(thief_among(&[]), None);
    }
}
