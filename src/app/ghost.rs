use super::{App, Mode, Replay, Screen};
use crate::i18n::tr3;

pub(super) fn eligible(r: &Replay) -> bool {
    r.net.is_none()
        && r.team.is_none()
        && matches!(r.mode, Mode::Cpu | Mode::Versus)
        && r.rec.first().is_some_and(|b| b.len() >= 2)
        && !r.rec.is_empty()
}

pub(super) fn tape_for(rec: &[Vec<u32>], slot: usize) -> Vec<u32> {
    rec.iter()
        .map(|b| b.get(slot).copied().unwrap_or(0))
        .collect()
}

pub(super) fn tape_frame(live_ticks: usize, tape: usize) -> usize {
    live_ticks.min(tape)
}

impl App {
    pub(crate) fn start_ghost_match(&mut self, r: Replay) -> bool {
        if !eligible(&r) {
            self.msg = tr3(
                "Fantasma: só replays 1v1 (CPU ou Versus) com dois lutadores.",
                "Ghost: only 1v1 replays (CPU or Versus) with two fighters.",
                "Fantasma: solo repeticiones 1v1 (CPU o Versus) con dos luchadores.",
            )
            .into();
            return false;
        }
        crate::app::replay_seek::clear();
        self.mode = r.mode;
        self.sel = r.sel;
        self.team = r.team.clone();
        self.pal = r.pal;
        self.team_pal = r.team_pal.clone();
        self.arcade = None;
        self.replaying = None;
        self.ghost = Some(r);
        self.audio.stop_music();
        self.screen = Screen::Vs { t: 0.0, step: 0 };
        true
    }

    pub(crate) fn play_ghost(&mut self, index: usize) -> bool {
        let Some(entry) = self.replay_list.get(index) else {
            return false;
        };
        match self.replay_from_stored(&entry.replay) {
            Ok(r) => {
                let ok = self.start_ghost_match(r);
                if ok {
                    self.audio.sfx("confirm");
                }
                ok
            }
            Err(e) => {
                self.msg = e;
                false
            }
        }
    }

    pub(crate) fn leave_ghost(&mut self) {
        crate::app::replay_seek::clear();
        self.audio.stop_music();
        self.session = None;
        self.replaying = None;
        self.ghost = None;
        self.team = None;
        self.refresh_replays();
        self.screen = Screen::Replays { cur: 0 };
    }

    pub(super) fn sync_ghost_hud(&mut self) {
        let Some(s) = self.session.as_mut() else {
            return;
        };
        let Some(g) = self.ghost.as_ref() else {
            s.hud.ghost = None;
            return;
        };
        let total = g.rec.len();
        let frame = tape_frame(s.rec.len(), total);
        let now = self.ui.t;
        let state = s
            .hud
            .ghost
            .get_or_insert_with(|| crate::hud::GhostHud::new(total));
        state.frame = frame;
        state.total = total;
        if state.ended() && state.ended_at.is_none() {
            state.ended_at = Some(now);
        }
    }

    pub(crate) fn ghost_state_json(&self) -> String {
        let Some(g) = self.ghost.as_ref() else {
            return "null".into();
        };
        let total = g.rec.len();
        let live = self.session.as_ref().map_or(0, |s| s.rec.len());
        let frame = tape_frame(live, total);
        let ended = total > 0 && frame >= total;
        format!("{{\"active\":true,\"frame\":{frame},\"tape\":{total},\"live\":{live},\"ended\":{ended}}}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn replay(mode: Mode, slots: usize, frames: usize) -> Replay {
        Replay {
            sel: (0, 1, 0),
            mode,
            team: None,
            rec: vec![vec![0; slots]; frames],
            rules: Default::default(),
            seed: 7,
            life: [1.0, 1.0],
            pal: [1, 1],
            team_pal: vec![],
            net: None,
        }
    }

    #[test]
    fn only_plain_1v1_replays_can_spar_a_ghost() {
        assert!(eligible(&replay(Mode::Cpu, 2, 30)));
        assert!(eligible(&replay(Mode::Versus, 2, 30)));
        assert!(!eligible(&replay(Mode::Watch, 2, 30)));
        assert!(!eligible(&replay(Mode::Training, 2, 30)));
        assert!(!eligible(&replay(Mode::Cpu, 1, 30)));
        assert!(!eligible(&replay(Mode::Cpu, 2, 0)));
        let mut team = replay(Mode::Cpu, 2, 30);
        team.team = Some(crate::app::Team::new(vec![0], vec![1], false));
        assert!(!eligible(&team));
    }

    #[test]
    fn the_ghost_tape_uses_the_second_slot_and_clamps_to_the_end() {
        let rec = vec![vec![4, 8], vec![0, 16], vec![1, 0]];
        assert_eq!(tape_for(&rec, 1), vec![8, 16, 0]);
        assert_eq!(tape_for(&rec, 0), vec![4, 0, 1]);
        assert_eq!(tape_frame(2, 3), 2);
        assert_eq!(tape_frame(9, 3), 3);
        assert_eq!(tape_frame(1, 0), 0);
    }
}
