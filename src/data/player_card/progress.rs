use super::challenges::{todays, Bout, Challenge};
use super::mastery::{XP_BOUT_LOSS, XP_BOUT_WIN};
use super::Record;

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct BoutReward {
    pub fighter: String,
    pub xp_before: u32,
    pub xp_after: u32,
    pub finished: Vec<Challenge>,
    pub boss_record: Option<super::BossBest>,
    pub streak: u32,
    pub streak_bonus: u32,
}

pub(crate) const STREAK_STEP: u32 = 3;
pub(crate) const STREAK_CAP: u32 = 15;

pub(crate) fn streak_bonus(won: bool, streak: u32) -> u32 {
    if won && streak >= 2 {
        ((streak - 1) * STREAK_STEP).min(STREAK_CAP)
    } else {
        0
    }
}

impl Record {
    pub(crate) fn daily_list(&self, seed: u64, roster: &[String]) -> Vec<Challenge> {
        todays(seed, roster)
    }

    pub(crate) fn fighter_xp_of(&self, id: &str) -> u32 {
        self.fighter_xp.get(id).copied().unwrap_or(0)
    }

    pub(crate) fn apply_bout(
        &mut self,
        bout: &Bout,
        rival: &str,
        date: &str,
        seed: u64,
        roster: &[String],
    ) -> BoutReward {
        self.apply_set(bout.won, &bout.fighter, rival);
        let xp_before = self.fighter_xp_of(&bout.fighter);
        let list = todays(seed, roster);
        self.daily.sync(date);
        let finished: Vec<Challenge> = self
            .daily
            .apply(&list, bout)
            .into_iter()
            .map(|k| list[k].clone())
            .collect();
        let bonus: u32 = finished.iter().map(|c| c.reward).sum();
        let streak_xp = streak_bonus(bout.won, self.streak);
        let gained = if bout.won { XP_BOUT_WIN } else { XP_BOUT_LOSS } + bonus + streak_xp;
        let xp_after = xp_before + gained;
        self.fighter_xp.insert(bout.fighter.clone(), xp_after);
        self.xp += bonus / 2;
        let boss_record = (bout.won && bout.daily_boss)
            .then(|| self.boss_best.offer(date, rival, bout.squad, bout.seconds))
            .flatten();
        BoutReward {
            fighter: bout.fighter.clone(),
            xp_before,
            xp_after,
            finished,
            boss_record,
            streak: if streak_xp > 0 { self.streak } else { 0 },
            streak_bonus: streak_xp,
        }
    }

    pub(crate) fn record_bout(
        &mut self,
        bout: &Bout,
        rival: &str,
        date: &str,
        seed: u64,
        roster: &[String],
    ) -> BoutReward {
        let reward = self.apply_bout(bout, rival, date, seed, roster);
        self.save();
        reward
    }
}
