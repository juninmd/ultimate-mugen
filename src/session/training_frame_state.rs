use ume_engine::matchs::Match;
use ume_engine::training_frame::FrameData;

#[derive(Clone, Copy)]
struct Exchange {
    attacker_idx: usize,
    defender_idx: usize,
    contact_tick: i64,
    guarded: bool,
    attacker_recovered: Option<i64>,
    defender_recovered: Option<i64>,
}

#[derive(Clone, Default)]
pub struct TrainingFrameState {
    pub overlay: bool,
    pub last: Option<FrameData>,
    move_key: Option<(usize, i32, i32)>,
    exchange: Option<Exchange>,
}

impl TrainingFrameState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn reset(&mut self) {
        self.last = None;
        self.move_key = None;
        self.exchange = None;
    }

    pub fn toggle(&mut self) -> bool {
        self.overlay = !self.overlay;
        self.overlay
    }

    pub fn tick(&mut self, m: &Match) {
        if !m.training {
            return;
        }
        self.advance_exchange(m);
        self.observe_attack(m);
    }

    fn advance_exchange(&mut self, m: &Match) {
        let Some(mut ex) = self.exchange else { return };
        let (Some(fa), Some(fd)) = (m.fighters.get(ex.attacker_idx), m.fighters.get(ex.defender_idx)) else {
            self.exchange = None;
            return;
        };
        if ex.attacker_recovered.is_none() && (fa.ctrl || (fa.move_type != 'A' && fa.hit_pause == 0)) {
            ex.attacker_recovered = Some(m.game_time);
        }
        if ex.defender_recovered.is_none() && (fd.ctrl || (fd.move_type != 'H' && fd.hit_shake == 0 && fd.hit_over_time <= 0)) {
            ex.defender_recovered = Some(m.game_time);
        }
        if let (Some(atk_t), Some(def_t)) = (ex.attacker_recovered, ex.defender_recovered) {
            let atk_dur = (atk_t - ex.contact_tick).max(1) as i32;
            let def_dur = (def_t - ex.contact_tick).max(1) as i32;
            let frames = def_dur - atk_dur;
            if let Some(fd) = self.last.as_mut() {
                if ex.guarded {
                    fd.block_advantage = frames;
                } else {
                    fd.hit_advantage = frames;
                }
            }
            self.exchange = None;
        } else if m.game_time - ex.contact_tick > 180 {
            self.exchange = None;
        } else {
            self.exchange = Some(ex);
        }
    }

    fn observe_attack(&mut self, m: &Match) {
        for (idx, f) in m.fighters.iter().enumerate() {
            if f.is_helper || f.move_type != 'A' {
                continue;
            }
            let Some(anim) = f.anim_def.anims.get(&f.anim_real) else { continue };
            let key = (f.side, f.state_no, f.anim_real);
            if self.move_key != Some(key) {
                self.move_key = Some(key);
                self.exchange = None;
                let (startup, active, recovery) = analyze_frames(
                    anim.frames.iter().map(|fr| (fr.time, !fr.clsn1.is_empty())),
                );
                self.last = Some(FrameData {
                    startup,
                    active,
                    recovery,
                    block_advantage: 0,
                    hit_advantage: 0,
                });
            }
            if f.move_contact == 1 && self.exchange.is_none() {
                if let Some((def_idx, def)) = m
                    .fighters
                    .iter()
                    .enumerate()
                    .find(|(i, other)| *i != idx && !other.is_helper && other.side != f.side)
                {
                    self.exchange = Some(Exchange {
                        attacker_idx: idx,
                        defender_idx: def_idx,
                        contact_tick: m.game_time,
                        guarded: def.ghv.guarded,
                        attacker_recovered: None,
                        defender_recovered: None,
                    });
                }
            }
            break;
        }
    }
}

fn analyze_frames(frames: impl Iterator<Item = (i32, bool)>) -> (i32, i32, i32) {
    let (mut elapsed, mut first_active, mut active, mut last_active_end) = (0, None, 0, 0);
    for (time, has_hitbox) in frames {
        let dur = if time < 0 { 1 } else { time };
        if has_hitbox {
            if first_active.is_none() {
                first_active = Some(elapsed + 1);
            }
            active += dur;
            last_active_end = elapsed + dur;
        }
        elapsed += dur;
    }
    let startup = first_active.unwrap_or(0);
    let recovery = if first_active.is_some() { (elapsed - last_active_end).max(0) } else { 0 };
    (startup, active, recovery)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_state_is_off_and_empty() {
        let state = TrainingFrameState::new();
        assert!(!state.overlay);
        assert!(state.last.is_none());
    }

    #[test]
    fn toggle_flips_overlay_and_reset_keeps_it() {
        let mut state = TrainingFrameState::new();
        assert!(state.toggle());
        state.last = Some(FrameData { startup: 4, active: 2, recovery: 8, block_advantage: -2, hit_advantage: 3 });
        state.reset();
        assert!(state.overlay);
        assert!(state.last.is_none());
    }

    #[test]
    fn analyze_frames_splits_startup_active_and_recovery() {
        assert_eq!(analyze_frames([(3, false), (2, true), (4, false)].into_iter()), (4, 2, 4));
        assert_eq!(analyze_frames([(-1, true), (2, false)].into_iter()), (1, 1, 2));
        assert_eq!(analyze_frames([(5, false)].into_iter()), (0, 0, 0));
    }
}
