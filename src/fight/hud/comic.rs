use crate::comic::balloon::Balloon;
use crate::comic::lettering::{sfx, Sfx};
use crate::comic::panel::Panel;
use crate::comic::{burst, ease_out, CREAM, FELT, INK};
use crate::gfx::*;
use crate::poly::with_a;
use crate::ui::{Align, Ui, VW};
use ume_engine::fighter::Fighter;
use ume_engine::matchs::{Announce, AnnounceKind, Match, BASE_H};

pub(super) mod combo;
mod picture;
pub(super) use picture::Picture;

pub type Heads = [Option<(f32, f32)>; 2];

const TICK: f32 = 1.0 / 60.0;
const RED: Color = Color::new(0.98, 0.27, 0.24, 1.0);
const GOLD: Color = Color::new(1.0, 0.83, 0.3, 1.0);

fn lettered(kind: AnnounceKind, letters: usize) -> (f32, Color) {
    match kind {
        AnnounceKind::Ko => (58.0, RED),
        AnnounceKind::Fight => (44.0, GOLD),
        _ if letters > 7 => (32.0, FELT),
        _ => (42.0, FELT),
    }
}

pub(super) fn announce(ui: &Ui, p: &impl Fn(f32, f32) -> Vec2, w: f32, a: &Announce) {
    let label = super::announce_text::label(a);
    let (size, fill) = lettered(a.kind, label.chars().count());
    let size = (size * VW * 0.8 / ui.measure(&label, size, true).max(1.0)).min(size);
    let seen = (a.time as f32 / 10.0).min(1.0);
    let since = (a.total - a.time) as f32 * TICK;
    let since = if crate::tweaks::current().reduce_motion {
        9.0
    } else {
        since
    };
    let at = ui.to_virtual(p(w / 2.0, BASE_H * super::announce::height(a.kind)));
    let wide = ui.measure(&label, size, true) * 1.0;
    if matches!(a.kind, AnnounceKind::Fight | AnnounceKind::Ko) {
        let k = crate::comic::spring_in(since / 0.18);
        burst::splash(
            ui,
            (at.x, at.y),
            (wide * 0.72 * k, size * 1.05 * k),
            with_a(fill, 0.36 * seen),
        );
    }
    let letters = Sfx {
        text: &label,
        x: at.x - wide * 0.5,
        y: at.y + size * 0.36,
        size,
        slope: 0.0,
        fill: with_a(fill, seen),
        edge: with_a(INK, seen),
    };
    sfx(ui, &letters, since * 1.6);
}

pub(super) struct Call<'a> {
    pub fighter: &'a Fighter,
    pub name: &'a str,
    pub tier: &'a str,
    pub at: (f32, f32),
    pub shown: f32,
}

pub(super) fn callout(ui: &Ui, call: &Call, ticks: f32) {
    let shown = |text: &str| crate::i18n::fighter_lines::shown(text).to_string();
    let (name, owner) = (
        shown(call.name),
        shown(&call.fighter.def.display_name).to_uppercase(),
    );
    let tag = format!("{} · {owner}", call.tier);
    let size = (30.0 * 620.0 / ui.measure(&name, 30.0, true).max(1.0)).clamp(18.0, 30.0);
    let half = ui
        .measure(&name, size, true)
        .max(ui.measure(&tag, 13.0, true) + 20.0)
        * 0.5
        + 26.0;
    let (cx, cy) = call.at;
    let seen = call.shown;
    let cy = cy + 14.0 * (1.0 - ease_out(ticks * TICK / 0.18));
    Panel::strip(ui, (cx, cy - 22.0), (half, 46.0), with_a(CREAM, seen));
    ui.text(
        &name,
        cx,
        cy + size * 0.42,
        size,
        with_a(INK, seen),
        Align::Center,
        true,
    );
    let (tab, left) = (ui.measure(&tag, 13.0, true) + 20.0, cx - half + 14.0);
    let tab = Panel::new([
        (left + 4.0, cy - 39.0),
        (left + tab, cy - 41.0),
        (left + tab - 4.0, cy - 18.0),
        (left, cy - 16.0),
    ]);
    let side = super::palette::side_color(call.fighter.side.min(1));
    tab.fill(
        ui,
        with_a(side, seen),
        with_a(crate::poly::shade(side, 0.72), seen),
    );
    tab.border(ui, 2.0, with_a(INK, seen));
    ui.text_bold(
        &tag,
        left + 10.0,
        cy - 24.0,
        13.0,
        with_a(WHITE, seen),
        with_a(INK, seen),
        Align::Left,
    );
}

const SPEECH_X: [f32; 2] = [335.0, 945.0];
const SPEECH_Y: f32 = 206.0;

fn mouth(head: Option<(f32, f32)>, side: usize) -> (f32, f32) {
    let (x, y) = head.unwrap_or((SPEECH_X[side], 420.0));
    let from = (SPEECH_X[side], SPEECH_Y);
    let y = y.max(SPEECH_Y + 96.0);
    let x = x.clamp(from.0 - 190.0, from.0 + 190.0);
    (from.0 + (x - from.0) * 0.8, from.1 + (y - from.1) * 0.8)
}

pub(crate) fn speech(
    ui: &Ui,
    text: &str,
    side: usize,
    heads: &Heads,
    accent: Color,
    (age, left): (f32, f32),
) {
    let side = side.min(1);
    let balloon = Balloon {
        text,
        x: SPEECH_X[side],
        y: SPEECH_Y,
        wide: 230.0,
        size: 19.0,
        tail: mouth(heads[side], side),
        accent,
    };
    let still = crate::tweaks::current().reduce_motion;
    balloon.draw(
        ui,
        if still {
            left.signum() * 9.0
        } else {
            age.min(left * 1.6)
        },
    );
}

pub(super) fn face_off(ui: &Ui, m: &Match, heads: &Heads) {
    let now = m.round_time as f32;
    let lead = |side: usize| m.roots().find(|f| f.side == side);
    let (Some(one), Some(two)) = (lead(0), lead(1)) else {
        return;
    };
    for (side, (f, other)) in [(one, two), (two, one)].into_iter().enumerate() {
        let (from, to) = if side == 0 {
            (8.0, 108.0)
        } else {
            (100.0, 210.0)
        };
        if now < from || now > to || !super::face_off::speaks(f) {
            continue;
        }
        let line = super::face_off::line(f, other, side == 1, super::face_off::pick(m));
        let [r, g, b] = f.def.color.map(|v| f32::from(v) / 255.0 * 0.62);
        speech(
            ui,
            &line,
            side,
            heads,
            Color::new(r, g, b, 1.0),
            ((now - from) * TICK, (to - now) * TICK),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_balloon_points_at_its_speaker_without_crossing_the_screen() {
        for side in [0, 1] {
            for head in [
                None,
                Some((-400.0, 90.0)),
                Some((1700.0, 700.0)),
                Some((SPEECH_X[side], 380.0)),
            ] {
                let (x, y) = mouth(head, side);
                assert!(
                    (x - SPEECH_X[side]).abs() <= 152.1 && y > SPEECH_Y + 60.0,
                    "{head:?}"
                );
            }
        }
    }

    #[test]
    fn the_knockout_is_the_loudest_word_and_stays_discreet() {
        let ko = lettered(AnnounceKind::Ko, 4).0;
        assert!(ko > lettered(AnnounceKind::Fight, 5).0 && ko <= 60.0);
    }
}
