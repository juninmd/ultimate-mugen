use super::App;
use crate::app::Screen;

fn middle_slot(len: usize, seed: usize) -> Option<usize> {
    if len < 4 {
        return None;
    }
    let lo = 1usize;
    let hi = len.saturating_sub(2);
    if lo > hi {
        return None;
    }
    let span = hi - lo + 1;
    Some(lo + seed % span)
}

impl App {
    pub(super) fn story_rival_or_interrupt(&mut self, index: usize) -> bool {
        if self.story_rival_cue(index) {
            self.screen = Screen::Cutscene {
                kind: 10,
                page: 0,
                t: 0.0,
            };
            return true;
        }
        self.maybe_rival_interrupt(index)
    }

    fn maybe_rival_interrupt(&mut self, index: usize) -> bool {
        let Some(run) = self.arcade.as_ref() else {
            return false;
        };
        if run.routed() || run.rival_interrupt_done || run.gauntlet {
            return false;
        }
        let boss = run.boss;
        let len = run.ladder.len();
        let seed = self.sel.0 ^ len.wrapping_mul(17) ^ 0xA11CE;
        let Some(slot) = middle_slot(len, seed) else {
            return false;
        };
        if index != slot {
            return false;
        }
        let current = run.ladder.get(index).copied();
        if current == boss || current.is_none() {
            return false;
        }
        let hero_id = self.player_char_id();
        let debt = crate::modes::rivalry::any_debt_for(&hero_id);
        let rival = debt
            .as_ref()
            .and_then(|rec| {
                let wanted = crate::boss::clean_id(&rec.rival);
                self.reg.chars.iter().position(|c| {
                    crate::boss::clean_id(&c.id) == wanted
                        && !c.broken.get()
                        && c.id != self.reg.chars[self.sel.0].id
                })
            })
            .or_else(|| {
                crate::boss::story::encounters(&hero_id)
                    .iter()
                    .find_map(|enc| {
                        let wanted = crate::boss::clean_id(enc.rival);
                        self.reg.chars.iter().position(|c| {
                            crate::boss::clean_id(&c.id) == wanted
                                && !c.broken.get()
                                && c.id != self.reg.chars[self.sel.0].id
                        })
                    })
            })
            .or(current);
        let Some(rival_idx) = rival else {
            return false;
        };
        if Some(rival_idx) == boss || rival_idx == self.sel.0 {
            return false;
        }
        if let Some(run) = self.arcade.as_mut() {
            run.rival_interrupt_done = true;
            if run.ladder.get(index).copied() != Some(rival_idx) {
                run.cut_in(index, rival_idx);
            }
        }
        self.sel.1 = rival_idx;
        self.sel.2 = self.arcade_stage_for(index, rival_idx, false, 0);
        if let Some(t) = self.team.as_mut() {
            t.members[1] = vec![rival_idx];
        }
        self.audio.sfx("select");
        self.screen = Screen::Cutscene {
            kind: 10,
            page: 0,
            t: 0.0,
        };
        true
    }
}

#[cfg(test)]
mod tests {
    use super::middle_slot;

    #[test]
    fn middle_slot_picks_inside_ladder() {
        assert_eq!(middle_slot(3, 0), None);
        assert_eq!(middle_slot(4, 0), Some(1));
        let slot = middle_slot(8, 99).unwrap();
        assert!((1..=6).contains(&slot));
    }

    #[test]
    fn middle_slot_is_deterministic() {
        assert_eq!(middle_slot(10, 42), middle_slot(10, 42));
    }
}
