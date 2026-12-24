use crate::app::{App, Mode};
use crate::session::Session;
use crate::stages::finale::Arena;

pub(crate) fn boss_rungs(ladder: &[usize], index: usize, boss: Option<usize>) -> usize {
    match ladder.get(index) {
        Some(&rung) if Some(rung) == boss => ladder[..=index].iter().filter(|&&other| other == rung).count(),
        _ => 0,
    }
}

impl App {
    pub(crate) fn arcade_boss_phase(&self) -> usize {
        match &self.arcade {
            Some(run) if self.mode == Mode::Arcade => boss_rungs(&run.ladder, run.index, self.boss_idx()),
            _ => 0,
        }
    }

    pub(crate) fn final_arena(&self) -> Option<Arena> {
        let phase = self.arcade_boss_phase();
        let run = self.arcade.as_ref()?;
        if !cfg!(feature = "builtin-stages") || phase == 0 || run.stage_override(run.index).is_some() {
            return None;
        }
        Some(crate::boss::final_arena(&self.reg.chars[run.ladder[run.index]].id, phase))
    }

    pub(crate) fn fight_stage_name(&self) -> &str {
        if self.mode == Mode::Arena3d {
            return crate::app::arena3d::RING_NAME;
        }
        self.final_arena().map_or(&self.reg.stages[self.sel.2].name, |arena| arena.name)
    }

    pub(crate) fn fight_stage_job(&self) -> crate::registry::StageJob {
        match self.final_arena() {
            Some(arena) => crate::registry::StageJob::finale(self.sel.2, arena),
            None => self.reg.prepare_stage(self.sel.2),
        }
    }

    pub(crate) fn finale_tune(&self, session: &mut Session, phase: usize) {
        if phase >= 2 {
            session.m.open_every_round_in_form(phase.min(3) as u8);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phases_count_only_the_boss_rungs_already_reached() {
        let ladder = [4, 7, 9, 9, 9];
        let phases: Vec<usize> = (0..6).map(|index| boss_rungs(&ladder, index, Some(9))).collect();
        assert_eq!(phases, [0, 0, 1, 2, 3, 0]);
        assert_eq!(boss_rungs(&ladder, 2, None), 0);
    }
}
