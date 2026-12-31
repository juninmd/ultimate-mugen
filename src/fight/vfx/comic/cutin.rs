use crate::comic::balloon::Caption;
use crate::comic::lettering::{sfx, Sfx};
use crate::comic::panel::Panel;
use crate::comic::{tone, FELT, INK};
use crate::gfx::*;
use crate::i18n::tr3;
use crate::poly::{lerp_c, with_a};
use crate::render::{Gfx, PlacedSprite};
use crate::ui::{Ui, VW};
use crate::vfx::Vfx;
use ume_engine::fighter::Fighter;
use ume_engine::matchs::Match;

const LENGTH: f32 = 0.92;
const LEAVING: f32 = 0.16;
const AWAY: f32 = 820.0;
const LEFT: Panel = Panel::new([
    (-30.0, 130.0),
    (690.0, 118.0),
    (636.0, 244.0),
    (-30.0, 250.0),
]);
const FACE: (f32, f32) = (138.0, 116.0);
const CLOSE_UP: f32 = 300.0;
const NAME: (f32, f32, f32) = (252.0, 194.0, 340.0);

fn mirrored(panel: Panel) -> Panel {
    let [a, b, c, d] = panel.corners.map(|(x, y)| (VW - x, y));
    Panel::new([b, a, d, c])
}

fn close_up(ui: &Ui, g: &mut Gfx, f: &Fighter, x: f32, flip: bool) -> Option<PlacedSprite> {
    let frame = f.def.anims.get(&0)?.frames.first()?;
    let forms = [1 + i32::from(f.form), 2, frame.group];
    let dressed = f.form > 0 && frame.group == 1;
    let group = if dressed {
        forms
            .into_iter()
            .find(|&group| f.def.sprites.contains_key(&(group, frame.index)))?
    } else {
        frame.group
    };
    let key = (group, frame.index);
    let sprite = f.def.sprites.get(&key)?;
    let body =
        crate::cinematic::standing_height(f) / (sprite.scale * f.def.scale_y * f.lscl).max(0.01);
    let k = CLOSE_UP / body.max(1.0);
    let axis = if flip {
        sprite.width - sprite.axis_x
    } else {
        sprite.axis_x
    };
    let head = sprite.axis_y - body;
    let tex = g.sprite_tex(&f.def, key, &f.remap)?;
    let at = vec2(ui.x(x - axis * k), ui.y(FACE.1 + 6.0 - head * k));
    Some(PlacedSprite {
        tex,
        at,
        size: vec2(sprite.width * k * ui.s, sprite.height * k * ui.s),
        flip,
    })
}

fn headline<'a>(owner: &'a str, form: &'a str) -> (&'a str, &'a str) {
    if form.is_empty() {
        (owner, tr3("ARTE SUPREMA", "SUPER ART", "ARTE SUPREMA"))
    } else {
        (form, owner)
    }
}

impl Vfx {
    pub(crate) fn draw_comic_cutin(&self, ui: &Ui, g: &mut Gfx, m: &Match) {
        let left = self.cinema.cutin_t;
        let owner = self.cinema.cutin_owner;
        let Some(f) = m.fighters.iter().find(|f| f.id == owner || f.root == owner) else {
            return;
        };
        let calm = crate::tweaks::current().reduce_motion;
        let since = if calm {
            LENGTH
        } else {
            (LENGTH - left).max(0.0)
        };
        let right = self.cinema.cutin_side != 0;
        let away = if right { AWAY } else { -AWAY };
        let place = if right { mirrored(LEFT) } else { LEFT };
        let gone = if calm {
            0.0
        } else {
            (1.0 - left / LEAVING).clamp(0.0, 1.0).powi(2)
        };
        let panel = place
            .arriving(since * 1.7, (away, 0.0))
            .moved(away * gone, 0.0, 1.0);
        let shift = panel.middle().0 - place.middle().0;
        let [r, green, b] = self.cinema.cutin_col;
        let color = Color::new(r, green, b, 1.0);
        let area = panel.bounds();
        panel.drop_shadow(ui);
        panel.fill(ui, color, lerp_c(color, INK, 0.72));
        set_clip(Some(&panel.screen(ui)));
        tone::halftone(
            ui,
            Rect::new(area.x, area.y + area.h * 0.35, area.w, area.h * 0.65),
            tone::Dense::Bottom,
            with_a(INK, 0.4),
        );
        tone::rush(
            ui,
            area,
            if calm { 0.3 } else { self.clock },
            if right { 1.0 } else { -1.0 },
            with_a(WHITE, 0.34),
        );
        let face = if right { VW - FACE.0 } else { FACE.0 } + shift;
        if let Some(sprite) = close_up(ui, g, f, face, right) {
            sprite.contour(3.0 * ui.s, INK);
            sprite.draw(WHITE);
        }
        set_clip(None);
        panel.border(ui, 9.0, FELT);
        panel.border(ui, 4.5, INK);
        let owner = f.def.display_name.to_uppercase();
        let (name, note) = headline(&owner, &self.comic.form);
        let (x, y, room) = NAME;
        let size = (46.0 * room / ui.measure(name, 46.0, true).max(1.0)).clamp(20.0, 46.0);
        let wide = ui.measure(name, size, true) * 0.98;
        let x = if right { VW - x - wide } else { x } + shift;
        sfx(
            ui,
            &Sfx {
                text: name,
                x,
                y,
                size,
                slope: -0.03,
                fill: FELT,
                edge: INK,
            },
            since * 2.2 - 0.1,
        );
        let wide_note = ui.measure(note, 14.0, false) + 18.0;
        Caption {
            text: note,
            x: if right { x + wide - wide_note } else { x },
            y: y + 14.0,
            wide: 300.0,
            size: 14.0,
        }
        .draw(ui, since - 0.18);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_second_player_sees_the_same_panel_from_the_other_side() {
        let (one, two) = (LEFT.bounds(), mirrored(LEFT).bounds());
        assert_eq!((one.y, one.w, one.h), (two.y, two.w, two.h));
        assert!((one.x + two.x + two.w - VW).abs() < 0.01);
        let [a, b, ..] = mirrored(LEFT).corners;
        assert!(a.0 < b.0, "the corners keep their order");
    }

    #[test]
    fn a_new_form_is_announced_by_its_own_name() {
        assert_eq!(
            headline("KUNG FU MAN", "AWAKENED"),
            ("AWAKENED", "KUNG FU MAN")
        );
        assert_eq!(headline("KUNG FU MAN", "").0, "KUNG FU MAN");
    }
}
