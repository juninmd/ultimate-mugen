use super::slant::{self, Plate};
use super::{
    boss_bar, danger, elements, energy, face, form_label, form_status, form_steps, guard, life_bar,
    opacity, passive_meter, round_pips, rush_marker, side_color, Hud,
};
use crate::gfx::*;
use crate::poly;
use crate::render::Gfx;
use crate::ui::{hex, Align, Ui};
use ume_engine::fighter::Fighter;
use ume_engine::flags::asf;
use ume_engine::matchs::{Match, BASE_W};
use ume_engine::potential::PotentialLevel;

const MARGIN: f32 = 2.5;
const FACE_TOP: f32 = 0.5;
const BAR_START: f32 = 37.0;
const BAR_WIDTH: f32 = 154.0;
const BAR_TOP: f32 = 10.6;
const BAR_HEIGHT: f32 = 7.4;
const NAME_SIZE: f32 = 6.2;
const NAME_MIN_WIDTH: f32 = 24.0;
const ICON: f32 = 8.0;
const ENERGY_HEIGHT: f32 = 3.2;
const ENERGY_SHIFT: f32 = 2.6;
const GUARD_ROOM: f32 = 3.2;
const CHIP_TEXT: f32 = 3.8;
const ALERT_WIDTH: f32 = 52.0;
const CENTER_ROOM: f32 = 14.0;
const PASSIVE_WIDTH: f32 = 46.0;
const ENERGY_COLORS: [&str; 4] = ["#2fa8ff", "#33e07a", "#ffcc33", "#ff4fd8"];

pub(super) struct Pen<'a, P, T, O> {
    pub ui: &'a Ui,
    pub p: &'a P,
    pub text: &'a T,
    pub outlined: &'a O,
    pub s: f32,
    pub gt: f32,
}

pub(super) struct Seat<'a> {
    pub side: usize,
    pub fighter: &'a Fighter,
    pub tag: Option<(&'static str, bool)>,
    pub mine: bool,
}

pub(super) fn scrim<P: Fn(f32, f32) -> Vec2>(p: &P) {
    let shape = [p(0.0, 0.0), p(BASE_W, 0.0), p(BASE_W, 38.0), p(0.0, 38.0)];
    poly::grad_v(
        &shape,
        Color::new(0.01, 0.01, 0.05, 0.62),
        Color::new(0.01, 0.01, 0.05, 0.0),
    );
}

fn mirrored(side: usize, x: f32, w: f32) -> f32 {
    if side == 0 {
        x
    } else {
        BASE_W - x - w
    }
}

fn at_inner_end(side: usize, x: f32, w: f32, room: f32, taken: f32) -> f32 {
    if side == 0 {
        x + w - room - taken
    } else {
        x + taken
    }
}

impl Hud {
    fn life_box(&self, side: usize) -> (f32, f32) {
        match self.bars.as_ref().and_then(|bars| bars[side]) {
            Some((x, w)) => {
                let x = x.clamp(0.0, BASE_W - 20.0);
                (x, w.clamp(20.0, (BASE_W - x - 4.0).max(20.0)))
            }
            None => (mirrored(side, BAR_START, BAR_WIDTH), BAR_WIDTH),
        }
    }

    pub(super) fn draw_side<P, T, O>(
        &mut self,
        pen: &Pen<P, T, O>,
        g: &mut Gfx,
        m: &Match,
        seat: &Seat,
    ) where
        P: Fn(f32, f32) -> Vec2,
        T: Fn(&str, f32, f32, f32, Color, Align, bool),
        O: Fn(&str, f32, f32, f32, Color, Align),
    {
        let Pen { p, text, s, gt, .. } = *pen;
        let (f, side) = (seat.fighter, seat.side);
        let drop = crate::tweaks::current().bar_offset_y;
        let (bx, bw) = self.life_box(side);
        let (by, bh) = (BAR_TOP + drop, BAR_HEIGHT);
        let stack = boss_bar::stack(m, f);
        let ratio = boss_bar::shown_ratio(f, stack.as_ref());
        let low = ratio < 0.25 && stack.is_none_or(|l| l.count <= 1);
        self.life.track(
            side,
            (f.life / f.life_max).max(0.0),
            gt,
            f.move_type == 'H' && f.hit_shake > 0,
        );
        let show_life = !f.has_assert(asf::NOLIFEBARDISPLAY);
        let guard_room = if f.ikemen.guard_max > 0.0 {
            GUARD_ROOM
        } else {
            0.0
        };
        let energy_y = by + bh + 2.4 + guard_room;
        let mut taken = 0.0;
        if !f.has_assert(asf::NOWINICONDISPLAY) {
            let inner = if side == 0 { bx + bw + 2.0 } else { bx - 2.0 };
            round_pips::draw(p, s, side, inner, by - 5.2, m.wins[side], m.rounds_to_win);
            taken += round_pips::width(m.rounds_to_win) + 1.0;
        }
        if show_life {
            self.life.draw(
                p,
                s,
                gt,
                life_bar::Bar {
                    side,
                    x: bx,
                    y: by,
                    w: bw,
                    h: bh,
                    ratio,
                    low,
                    stack,
                },
            );
            boss_bar::draw_count(pen.outlined, stack.as_ref(), bx + 3.5, by + bh - 0.9);
            boss_bar::draw_status(pen.outlined, m, f, bx + 3.5, by + bh - 0.9);
            if low && danger::shows(ratio) {
                danger::draw_badge(
                    p,
                    text,
                    s,
                    gt,
                    at_inner_end(side, bx, bw, danger::BADGE_W, taken),
                    by - 6.6,
                    side,
                );
                taken += danger::BADGE_W + 3.0;
            }
            if !f.has_assert(asf::NOFACEDISPLAY) {
                let x = mirrored(side, MARGIN, face::SIZE);
                face::draw(p, g, s, f, (x, FACE_TOP + drop), side);
                if let Some(tag) = seat.tag {
                    player_chip(pen, side, x, FACE_TOP + drop + face::SIZE, tag);
                }
            }
        }
        if !f.has_assert(asf::NOPOWERBARDISPLAY) {
            let colors = ENERGY_COLORS.map(hex);
            let width = form_steps::width(f);
            let x = at_inner_end(side, bx, bw, width, taken);
            form_steps::draw(
                &form_steps::Row {
                    p,
                    text,
                    s,
                    gt,
                    side,
                    x,
                    y: by - 6.2,
                    colors,
                },
                f,
            );
            taken += width;
            let shift = if side == 0 {
                -ENERGY_SHIFT
            } else {
                ENERGY_SHIFT
            };
            self.draw_energy(pen, seat, (bx + shift, energy_y, bw), colors);
        }
        let below = energy_y + ENERGY_HEIGHT + 2.2;
        if !f.has_assert(asf::NONAMEDISPLAY) {
            draw_name(
                pen,
                seat,
                (bx, by, bw),
                (bw - taken - ICON - 4.0).max(NAME_MIN_WIDTH),
            );
            form_label::draw(
                p,
                text,
                pen.ui,
                s,
                gt,
                f,
                side,
                if side == 0 { bx - 4.0 } else { bx + bw + 4.0 },
                below,
            );
        }
        if show_life {
            let rail = at_inner_end(side, bx, bw, PASSIVE_WIDTH, CENTER_ROOM);
            opacity::scope(opacity::PASSIVE, || {
                passive_meter::draw(
                    p,
                    s,
                    gt,
                    f,
                    &passive_meter::Bar {
                        x: rail,
                        y: below,
                        w: PASSIVE_WIDTH,
                        side,
                    },
                )
            });
            let alert = (
                at_inner_end(side, bx, bw, ALERT_WIDTH, CENTER_ROOM),
                below - 0.6,
                ALERT_WIDTH,
            );
            let window = m
                .fighters
                .iter()
                .position(|x| x.id == f.id)
                .and_then(|i| m.rush_window(i));
            opacity::scope(opacity::GUARD, || {
                guard::draw(p, text, s, gt, f, (bx, by + bh + 1.5, bw), alert, side);
                rush_marker::draw(p, text, s, gt, window, alert, side);
            });
        }
    }

    fn draw_energy<P, T, O>(
        &mut self,
        pen: &Pen<P, T, O>,
        seat: &Seat,
        frame: (f32, f32, f32),
        colors: [Color; 4],
    ) where
        P: Fn(f32, f32) -> Vec2,
        T: Fn(&str, f32, f32, f32, Color, Align, bool),
    {
        let Pen { p, text, s, gt, .. } = *pen;
        let (f, side, (x, y, w)) = (seat.fighter, seat.side, frame);
        let (label, color) = energy_label(f, seat.mine, gt);
        let chip_w = if label.is_empty() {
            0.0
        } else {
            (measure_text(
                &label,
                Some(&pen.ui.display),
                (CHIP_TEXT * s).max(9.0) as u16,
                1.0,
            )
            .width
                / s
                + 7.0)
                .max(18.0)
        };
        let gauge_w = (w - if chip_w > 0.0 { chip_w + 4.0 } else { 0.0 }).max(20.0);
        self.energy.track(side, f.power);
        let gauge_x = if side == 0 { x } else { x + w - gauge_w };
        self.energy.draw(&energy::Cell {
            p,
            s,
            gt,
            side,
            x: gauge_x,
            y,
            w: gauge_w,
            h: ENERGY_HEIGHT,
            power: f.power,
            colors,
        });
        if chip_w > 0.0 {
            let cx = at_inner_end(side, x, w, chip_w, 0.0);
            let chip = slant::quad(p, side, cx, y - 1.1, chip_w, ENERGY_HEIGHT + 2.2);
            poly::solid(&chip, Color::new(0.04, 0.03, 0.10, 0.9));
            poly::outline(&chip, 0.45 * s, poly::with_a(color, color.a * 0.6));
            text(
                &label,
                cx + chip_w / 2.0,
                y + 2.9,
                CHIP_TEXT,
                color,
                Align::Center,
                true,
            );
        }
    }
}

fn energy_label(f: &Fighter, mine: bool, gt: f32) -> (String, Color) {
    if f.potential.level != PotentialLevel::Idle {
        let seconds = (f.potential.time.max(0) + 59) / 60;
        let name = if f.potential.level == PotentialLevel::Fury {
            crate::i18n::tr3("MODO FÚRIA", "FURY MODE", "MODO FURIA")
        } else {
            crate::i18n::tr3("POTENCIAL", "POTENTIAL", "POTENCIAL")
        };
        return (
            format!("{name} · {seconds}s"),
            Color::new(0.65, 1.0, 0.85, 0.9),
        );
    }
    if f.form_count() == 0 {
        return (String::new(), WHITE);
    }
    let cost = f.next_form_cost();
    let ready = cost.is_some_and(|cost| f.power >= cost);
    let color = if ready && mine && f.alive {
        Color::new(1.0, 0.85, 0.3, 0.65 + 0.35 * (gt * 5.0).sin().abs())
    } else if cost.is_none() {
        Color::new(1.0, 0.9, 0.55, 0.85)
    } else {
        Color::new(1.0, 1.0, 1.0, 0.8)
    };
    (form_status::chip(f, ready, mine), color)
}

fn draw_name<P, T, O>(pen: &Pen<P, T, O>, seat: &Seat, bar: (f32, f32, f32), room: f32)
where
    P: Fn(f32, f32) -> Vec2,
    T: Fn(&str, f32, f32, f32, Color, Align, bool),
    O: Fn(&str, f32, f32, f32, Color, Align),
{
    let ((bx, by, bw), side) = (bar, seat.side);
    let icon_x = if side == 0 {
        bx + 1.0
    } else {
        bx + bw - 1.0 - ICON
    };
    let has_icon = seat.fighter.def.element.is_some();
    elements::draw(
        seat.fighter.def.element,
        (pen.p)(icon_x, by - ICON - 1.6),
        pen.s,
        pen.ui,
    );
    let name = seat.fighter.def.display_name.to_uppercase();
    let natural = measure_text(
        &name,
        Some(&pen.ui.display),
        (NAME_SIZE * pen.s).max(9.0) as u16,
        1.0,
    )
    .width
        / pen.s;
    let size = NAME_SIZE * (room / natural.max(1.0)).min(1.0);
    let inset = if has_icon { ICON + 2.4 } else { 2.0 };
    let (x, align) = if side == 0 {
        (bx + inset, Align::Left)
    } else {
        (bx + bw - inset, Align::Right)
    };
    (pen.outlined)(&name, x, by - 3.0, size, WHITE, align);
}

fn player_chip<P, T, O>(
    pen: &Pen<P, T, O>,
    side: usize,
    x: f32,
    bottom: f32,
    (label, human): (&str, bool),
) where
    P: Fn(f32, f32) -> Vec2,
    T: Fn(&str, f32, f32, f32, Color, Align, bool),
{
    let (w, h) = (14.0, 5.0);
    let left = x + (face::SIZE - w) / 2.0;
    let accent = side_color(side);
    let plate = Plate {
        x: left,
        y: bottom - 4.6,
        w,
        h,
        rim: 0.6,
        accent,
    };
    slant::plate(pen.p, pen.s, side, &plate);
    let fill = slant::quad(pen.p, side, left, bottom - 4.6, w, h);
    if human {
        poly::grad_v(&fill, poly::shade(accent, 0.95), poly::shade(accent, 0.55));
    }
    (pen.text)(
        label,
        left + w / 2.0 + slant::lean(side) * h * 0.5,
        bottom - 0.7,
        4.0,
        WHITE,
        Align::Center,
        true,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_two_sides_are_mirror_images() {
        let left = mirrored(0, BAR_START, BAR_WIDTH);
        let right = mirrored(1, BAR_START, BAR_WIDTH);
        assert!((left + BAR_WIDTH - (BASE_W - right)).abs() < 1e-3);
        assert_eq!(
            at_inner_end(0, left, BAR_WIDTH, 10.0, 0.0),
            left + BAR_WIDTH - 10.0
        );
        assert_eq!(at_inner_end(1, right, BAR_WIDTH, 10.0, 0.0), right);
    }

    #[test]
    fn a_screenpack_bar_that_overflows_is_kept_on_screen() {
        let mut hud = Hud::new();
        hud.bars = Some([Some((400.0, 900.0)), None]);
        let (x, w) = hud.life_box(0);
        assert!(x + w <= BASE_W);
        assert_eq!(hud.life_box(1).1, BAR_WIDTH);
    }
}
