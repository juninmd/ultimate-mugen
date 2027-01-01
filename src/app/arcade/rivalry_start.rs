use crate::app::{App, Screen};
use crate::modes::rivalry;

use super::{RivalAfter, RivalNext, RIVAL_AFTER};

impl App {
    pub(in crate::app) fn rival_info_for_index(
        &self,
        index: usize,
    ) -> Option<(String, String, String, String)> {
        let run = self.arcade.as_ref()?;
        let opp = *run.ladder.get(index)?;
        let hero_id = self.player_char_id();
        let rival_id = crate::boss::clean_id(&self.reg.chars[opp].id);
        let is_rival = crate::boss::story::encounters(&hero_id)
            .iter()
            .any(|e| e.rival == rival_id);
        if !is_rival {
            return None;
        }
        Some((
            hero_id,
            rival_id.to_string(),
            self.reg.chars[self.sel.0].name.clone(),
            self.reg.chars[opp].name.clone(),
        ))
    }

    pub(in crate::app) fn start_rival_after(
        &mut self,
        index: usize,
        hero_won: bool,
        next: RivalNext,
    ) -> bool {
        let Some((hero, rival, hero_name, rival_name)) = self.rival_info_for_index(index) else {
            return false;
        };
        if self
            .arcade
            .as_ref()
            .is_some_and(|run| run.rivalry_after.is_some() || run.rivalry_done == Some(index))
        {
            return false;
        }
        let _ = rivalry::note_outcome(&hero, &rival, hero_won);
        if let Some(run) = self.arcade.as_mut() {
            run.rivalry_done = Some(index);
            if hero_won {
                run.chronicle.rival_won = true;
            }
            run.rivalry_after = Some(RivalAfter {
                hero,
                rival,
                hero_name,
                rival_name,
                hero_won,
                next,
            });
        }
        self.screen = Screen::Cutscene {
            kind: RIVAL_AFTER,
            page: 0,
            t: 0.0,
        };
        true
    }
}
