use super::team_marker::{pointer, shown, team_color, Heading};
use super::MatchRenderer;
use crate::ui::Ui;
use ume_engine::matchs::Match;

const SIDE_MARGIN: f32 = 16.0;
const BELOW: f32 = 0.88;
const ABOVE: f32 = 0.27;

pub(super) fn draw(
    m: &Match,
    human: &[u32],
    ui: &Ui,
    scale: f32,
    on_screen: impl Fn((f32, f32)) -> (f32, f32),
) {
    if m.power_arena {
        return;
    }
    for f in m
        .roots()
        .filter(|f| shown(m, f) && (m.sky_lift > 0.0 || f.super_jumping()))
    {
        let feet = MatchRenderer::sy(m, f.pos.y + f.lane) + m.sky_lift;
        let Some(heading) = lost(feet, f.height_top(), m.view_h) else {
            continue;
        };
        let x = MatchRenderer::sx(m, f.pos.x).clamp(SIDE_MARGIN, m.view_w - SIDE_MARGIN);
        let y = m.view_h
            * if heading == Heading::Down {
                BELOW
            } else {
                ABOVE
            };
        let (cx, cy) = on_screen((x, y));
        let label = human
            .iter()
            .position(|&h| h == f.id)
            .map(|slot| if slot == 0 { "P1" } else { "P2" });
        pointer(
            (cx, cy),
            scale * 1.5,
            m.game_time,
            label,
            team_color(f.faction, 1.0),
            ui,
            heading,
        );
    }
}

fn lost(feet: f32, height: f32, view_h: f32) -> Option<Heading> {
    if feet - height > view_h {
        Some(Heading::Down)
    } else if feet < 0.0 {
        Some(Heading::Up)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_fighter_wholly_out_of_view_gets_a_pointer() {
        assert_eq!(lost(200.0, 60.0, 240.0), None);
        assert_eq!(lost(280.0, 60.0, 240.0), None);
        assert_eq!(lost(320.0, 60.0, 240.0), Some(Heading::Down));
        assert_eq!(lost(20.0, 60.0, 240.0), None);
        assert_eq!(lost(-5.0, 60.0, 240.0), Some(Heading::Up));
    }
}
