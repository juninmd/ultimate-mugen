use crate::comic::panel::Panel;
use crate::comic::{FELT, INK};
use crate::gfx::*;
use crate::poly::lerp_c;
use crate::render::still::Still;
use crate::render::Gfx;
use crate::ui::Ui;
use ume_engine::fighter::Fighter;
use ume_engine::matchs::Match;

const SHOWN: i64 = 72;
const LEAVING: f32 = 12.0;
const REST: i64 = 150;
const PLACE: Panel = Panel::new([(18.0, 566.0), (236.0, 556.0), (228.0, 700.0), (26.0, 706.0)]);

#[derive(Default)]
pub(crate) struct Picture {
    fallen: Vec<u32>,
    shown: Option<(Still, Color, i64)>,
}

fn beaten_by<'a>(m: &'a Match, fallen: &Fighter, human: &[u32]) -> Option<&'a Fighter> {
    let hand = m
        .fighters
        .iter()
        .find(|f| Some(f.id) == fallen.last_hit_by)?;
    let mine = |f: &Fighter| {
        if human.is_empty() {
            f.side == 0
        } else {
            human.contains(&f.id)
        }
    };
    m.fighters
        .iter()
        .find(|f| f.id == hand.root && f.alive && f.side != fallen.side && mine(f))
}

impl Picture {
    fn news<'a>(&mut self, m: &'a Match, human: &[u32]) -> Option<(&'a Fighter, &'a Fighter)> {
        let mut news = None;
        for f in m.roots().filter(|f| !f.destroyed) {
            let known = self.fallen.contains(&f.id);
            if f.alive && known {
                self.fallen.retain(|&id| id != f.id);
            } else if !f.alive && !known {
                self.fallen.push(f.id);
                news = beaten_by(m, f, human).map(|winner| (winner, f)).or(news);
            }
        }
        news
    }

    pub(crate) fn observe(&mut self, g: &mut Gfx, m: &Match, human: &[u32]) {
        let now = m.game_time;
        if self
            .shown
            .as_ref()
            .is_some_and(|(.., at)| !(0..REST).contains(&(now - at)))
        {
            self.shown = None;
        }
        let Some((winner, loser)) = self.news(m, human) else {
            return;
        };
        if self.shown.is_some() || m.round_state != 2 || !m.crowded() {
            return;
        }
        let [r, green, b] = winner.def.color.map(|v| f32::from(v) / 255.0);
        self.shown = Still::of_pair(g, m, winner, loser)
            .map(|still| (still, Color::new(r, green, b, 1.0), now));
    }

    pub(crate) fn draw(&self, ui: &Ui, m: &Match) {
        let Some((still, accent, at)) = self
            .shown
            .as_ref()
            .filter(|(.., at)| m.game_time - at < SHOWN)
        else {
            return;
        };
        let since = (m.game_time - at) as f32;
        let calm = crate::tweaks::current().reduce_motion;
        let gone = if calm {
            0.0
        } else {
            (1.0 - (SHOWN as f32 - since) / LEAVING).clamp(0.0, 1.0)
        };
        let panel = PLACE
            .arriving(if calm { 9.0 } else { since / 40.0 }, (-260.0, 0.0))
            .moved(-270.0 * gone, 0.0, 1.0);
        panel.drop_shadow(ui);
        panel.fill(ui, *accent, lerp_c(INK, *accent, 0.3));
        set_clip(Some(&panel.screen(ui)));
        still.scene(ui, panel.bounds(), *accent, 1.6);
        set_clip(None);
        panel.border(ui, 7.0, FELT);
        panel.border(ui, 3.5, INK);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use ume_engine::chardef::CharDef;
    use ume_engine::common::{common_def, flat_stage};

    #[test]
    fn only_a_knockout_by_the_players_own_hand_makes_the_picture_once() {
        let mut m = Match::new(common_def(), None, flat_stage());
        for side in [0, 1, 1] {
            m.add_player(Arc::new(CharDef::empty("akio")), side, 0, 1);
        }
        let ids: Vec<u32> = m.fighters.iter().map(|f| f.id).collect();
        let mut picture = Picture::default();
        assert!(picture.news(&m, &ids[..1]).is_none());
        m.fighters[1].alive = false;
        m.fighters[1].last_hit_by = Some(ids[2]);
        assert!(
            picture.news(&m, &ids[..1]).is_none(),
            "beaten by somebody else"
        );
        m.fighters[2].alive = false;
        m.fighters[2].last_hit_by = Some(ids[0]);
        assert_eq!(
            picture.news(&m, &ids[..1]).map(|(w, l)| (w.id, l.id)),
            Some((ids[0], ids[2]))
        );
        assert!(
            picture.news(&m, &ids[..1]).is_none(),
            "the same fall is told once"
        );
    }
}
