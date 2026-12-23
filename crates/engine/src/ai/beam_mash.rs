use crate::input::k;
use crate::matchs::Match;

pub const MASH_FASTEST: i64 = 4;
pub const MASH_SLOWEST: i64 = 12;

pub fn mash_period(level: i32) -> i64 {
    (MASH_SLOWEST - level.clamp(0, 8) as i64).max(MASH_FASTEST)
}

pub fn beam_mash(m: &Match, me: usize, level: i32) -> Option<u32> {
    let c = m.beam_clash?;
    let id = m.fighters.get(me)?.id;
    if !c.owners.contains(&id) {
        return None;
    }
    let period = mash_period(level);
    let phase = (m.game_time + me as i64 * 3).rem_euclid(period);
    Some(if phase < period / 2 { k::A } else { 0 })
}
