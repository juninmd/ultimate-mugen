use super::*;
use crate::nemesis::{How, Memory};
use ume_engine::matchs::Match;

const TICKS: i64 = 60;

fn life_share(m: &Match, i: usize) -> f32 {
    let f = &m.fighters[i];
    if f.life_max > 0.0 { (f.life / f.life_max).clamp(0.0, 1.0) } else { 0.0 }
}

pub(super) fn beater(m: &Match) -> Option<usize> {
    let hero = m.fighters.iter().find(|f| !f.is_helper && f.side == 0)?;
    let rival = |i: &usize| m.fighters[*i].side == 1 && !m.fighters[*i].is_helper && !m.fighters[*i].destroyed;
    let hand = hero.last_hit_by.and_then(|id| m.fighters.iter().find(|f| f.id == id)).map(|f| f.root);
    let blow = hand.and_then(|root| m.fighters.iter().position(|f| f.id == root)).filter(rival);
    let standing = (0..m.fighters.len()).filter(rival).filter(|&i| m.fighters[i].alive);
    blow.or_else(|| standing.max_by(|&a, &b| m.fighters[a].life.total_cmp(&m.fighters[b].life)))
}

impl App {
    fn nemesis_memory(&self, at: usize) -> Option<Memory> {
        let session = self.session.as_ref()?;
        let seconds = u32::try_from(crate::match_stats::snapshot().ticks / TICKS).unwrap_or(0);
        Some(Memory {
            hero: crate::registry::short_name(&self.reg.chars[self.sel.0].name).to_string(),
            hero_id: self.player_char_id(),
            place: self.fight_stage_name().to_string(),
            how: How::told(session.m.won_by_ko, life_share(&session.m, at), seconds),
            seconds,
        })
    }

    pub(super) fn nemesis_rises(&mut self, who: usize, at: usize) -> bool {
        let Some(memory) = self.nemesis_memory(at) else { return false };
        let (id, name) = (self.nemesis_id(who).to_string(), self.reg.chars[who].name.clone());
        let rise = self.nemesis.kept.beaten_by(&id, &name, memory);
        self.nemesis.kept.save();
        let Some(nemesis) = self.nemesis.kept.of(&id).cloned() else { return false };
        let still = self.journey_last(1).cloned();
        self.nemesis.told = Some(Told { nemesis, who, rise, still });
        true
    }

    pub(super) fn nemesis_is_avenged(&mut self, who: usize) -> bool {
        let id = self.nemesis_id(who).to_string();
        let Some(nemesis) = self.nemesis.kept.avenged(&id) else { return false };
        self.nemesis.kept.save();
        let still = self.journey_last(0).cloned();
        self.nemesis.told = Some(Told { nemesis, who, rise: Rise::Stronger, still });
        true
    }

    pub(crate) fn nemesis_settles(&mut self, winner: usize) -> bool {
        if self.mode != Mode::Arcade || self.replaying.is_some() || self.arcade.is_none() {
            return false;
        }
        let Some(session) = self.session.as_ref().filter(|s| self.nemesis.settled != Some(s.seed)) else { return false };
        self.nemesis.settled = Some(session.seed);
        let (who, at) = (self.sel.1, beater(&session.m));
        if winner == 0 {
            let over = self.arcade.as_ref().is_some_and(|run| run.hunted() && run.ladder.get(run.index + 1) != Some(&who));
            if !over || !self.nemesis_is_avenged(who) {
                return false;
            }
            if let Some(run) = self.arcade.as_mut() {
                run.hunt = None;
            }
            self.audio.stop_music();
            self.screen = REVENGE_PAGE;
            return true;
        }
        let Some(at) = at else { return false };
        if !self.nemesis_rises(who, at) {
            return false;
        }
        self.nemesis_marks_the_ladder(who);
        self.audio.stop_music();
        self.screen = RISE_PAGE;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ume_engine::common::{common_def, flat_stage};

    #[test]
    fn the_one_who_landed_the_last_blow_is_remembered_and_a_fall_blames_the_strongest_left() {
        let mut m = Match::new(common_def(), None, flat_stage());
        for side in [0, 1, 1] {
            m.add_player(Arc::new(CharDef::empty("npc")), side, 0, 1);
        }
        m.fighters[2].life = m.fighters[1].life + 10.0;
        assert_eq!(beater(&m), Some(2));
        m.fighters[0].last_hit_by = Some(m.fighters[1].id);
        assert_eq!(beater(&m), Some(1));
        m.fighters[0].last_hit_by = Some(m.fighters[0].id);
        assert_eq!(beater(&m), Some(2));
    }
}
