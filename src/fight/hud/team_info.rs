use super::{side_color, TILE_GAP, TILE_W};
use crate::gfx::*;
use crate::i18n::tr3;
use crate::ui::Align;
use ume_engine::matchs::{Match, BASE_H, BASE_W};

const STRIP_LEFT: f32 = 4.0;
const STRIP_PADDING: f32 = 5.0;
const CENTER_CLEARANCE: f32 = 64.0;

pub(super) struct Panel<'a> {
    pub text: &'a dyn Fn(&str, f32, f32, f32, Color, Align, bool),
    pub outlined: &'a dyn Fn(&str, f32, f32, f32, Color, Align),
    pub w: f32,
    pub solo: bool,
    pub paused: bool,
    pub tiles: [usize; 2],
    pub leads: [Option<String>; 2],
}

fn strip_end(tiles: usize) -> f32 {
    STRIP_LEFT + tiles as f32 * (TILE_W + TILE_GAP) + STRIP_PADDING
}

fn covers_center(tiles: usize, w: f32) -> bool {
    tiles > 0 && strip_end(tiles) > w / 2.0 - CENTER_CLEARANCE
}

pub(crate) fn crowds_center(m: &Match) -> bool {
    m.team_simul
        && !m.lanes.active
        && (0..2).any(|side| {
            covers_center(
                m.roots()
                    .filter(|f| f.side.min(1) == side)
                    .count()
                    .saturating_sub(1),
                BASE_W,
            )
        })
}

fn tally(m: &Match, side: usize) -> (usize, usize) {
    if let Some(swarm) = m.swarm.as_ref().filter(|_| side == 1) {
        return (swarm.remaining() as usize, swarm.total as usize);
    }
    m.roots()
        .filter(|f| f.side == side)
        .fold((0, 0), |(alive, total), f| {
            (alive + f.alive as usize, total + 1)
        })
}

pub(super) fn draw(panel: &Panel, m: &Match) {
    let crowded = panel.tiles.iter().any(|&n| covers_center(n, panel.w));
    let counted = m.team_simul && !m.lanes.active;
    if counted && !crowded && !m.holds_court() {
        for (side, dir) in [(0, -1.0), (1, 1.0)] {
            let (alive, total) = tally(m, side);
            (panel.outlined)(
                &format!("{alive}/{total}"),
                panel.w / 2.0 + dir * 22.0,
                34.0,
                6.4,
                side_color(side),
                Align::Center,
            );
        }
    }
    if counted && !panel.paused && panel.solo && tally(m, 0).0 > 1 {
        let hint = tr3(
            "TAB · TROCAR DE LUTADOR",
            "TAB · SWITCH FIGHTER",
            "TAB · CAMBIAR DE LUCHADOR",
        );
        (panel.text)(
            hint,
            panel.w / 2.0,
            BASE_H - 20.0,
            5.2,
            Color::new(1.0, 1.0, 1.0, 0.6),
            Align::Center,
            true,
        );
    }
    for side in 0..2 {
        let (Some(lead), true) = (panel.leads[side].as_ref(), panel.tiles[side] > 0) else {
            continue;
        };
        let off = strip_end(panel.tiles[side]) + STRIP_PADDING - 2.0;
        let (x, align) = if side == 0 {
            (off, Align::Left)
        } else {
            (panel.w - off, Align::Right)
        };
        let mut label = format!("{} {lead}", tr3("TIME", "TEAM", "EQUIPO"));
        if counted && crowded {
            let (alive, total) = tally(m, side);
            label = format!("{label}  {alive}/{total}");
        }
        (panel.outlined)(&label, x, 41.0, 5.2, side_color(side), align);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_boss_squad_strip_reaches_the_banner_column() {
        assert!(!covers_center(0, BASE_W));
        assert!(!covers_center(6, BASE_W));
        assert!(covers_center(19, BASE_W));
        assert!(strip_end(19) < BASE_W);
    }
}
