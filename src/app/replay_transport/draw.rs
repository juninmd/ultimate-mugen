use super::*;
use crate::i18n::tr3;

fn speed_label(speed: f32) -> &'static str {
    if (speed - 1.0).abs() < 0.01 {
        tr3("1x", "1x", "1x")
    } else if (speed - 2.0).abs() < 0.01 {
        tr3("2x", "2x", "2x")
    } else {
        tr3("4x", "4x", "4x")
    }
}

fn clock(ticks: usize) -> String {
    let total = ticks as f32 / 60.0;
    format!("{:02}:{:04.1}", (total / 60.0) as u32, total % 60.0)
}

pub(in crate::app) fn draw(app: &mut App) {
    let Some(total) = app.replaying.as_ref().map(|r| r.rec.len()) else {
        return;
    };
    let Some((paused, tick, speed)) = app
        .session
        .as_ref()
        .map(|s| (s.paused, s.rec.len().min(total), s.speed()))
    else {
        return;
    };
    let finished = ended(tick, total);
    let (bx, by, bw, bh) = BAR;
    app.ui.adapted_glass(bx, by, bw, bh, hex(GOLD), 1.0);
    let ui = &app.ui;
    let (tx, ty, tw, th) = timeline_rect();
    ui.rect(tx, ty, tw, th, Color::new(0.03, 0.02, 0.08, 0.9));
    let frac = fraction(tick, total);
    if frac > 0.0 {
        ui.rect(tx, ty + 3.0, tw * frac, th - 6.0, hex(GOLD));
    }
    for k in 1..4 {
        let x = tx + tw * k as f32 / 4.0 - 0.5;
        ui.rect(x, ty + 2.0, 1.0, th - 4.0, alpha(WHITE, 0.4));
    }
    ui.rect_lines(tx, ty, tw, th, 1.0, alpha(hex(GOLD), 0.75));
    let knob = tx + tw * frac;
    ui.rect(knob - 2.5, ty - 2.0, 5.0, th + 4.0, hex("#fff2b0"));
    let info_y = by + 50.0;
    let label = format!("{}  {tick}/{total}", tr3("REPLAY", "REPLAY", "REPETICIÓN"));
    ui.text(&label, tx, info_y, 14.0, hex(LIGHT), Align::Left, true);
    let elapsed = format!("{} / {}", clock(tick), clock(total));
    ui.text(
        &elapsed,
        tx + tw / 2.0,
        info_y,
        14.0,
        hex(MUTED),
        Align::Center,
        false,
    );
    ui.text(
        speed_label(speed),
        tx + tw,
        info_y,
        14.0,
        hex(GOLD),
        Align::Right,
        true,
    );
    if paused && !finished {
        let w = 132.0;
        let x = VW / 2.0 - w / 2.0;
        ui.rect(x, 556.0, w, 30.0, Color::new(0.04, 0.02, 0.10, 0.86));
        ui.rect_lines(x, 556.0, w, 30.0, 1.5, hex(GOLD));
        ui.text(
            tr3("PAUSADO", "PAUSED", "EN PAUSA"),
            VW / 2.0,
            577.0,
            15.0,
            hex(GOLD),
            Align::Center,
            true,
        );
    }
    if finished && !crate::app::replay_seek::is_seeking() {
        let (ex, ey, ew, eh) = ENDED;
        ui.rect(ex, ey, ew, eh, Color::new(0.04, 0.02, 0.10, 0.94));
        ui.rect_lines(ex, ey, ew, eh, 2.0, hex(GOLD));
        ui.text(
            tr3("REPLAY TERMINOU", "REPLAY ENDED", "REPETICIÓN TERMINADA"),
            ex + ew / 2.0,
            ey + 34.0,
            22.0,
            hex(GOLD),
            Align::Center,
            true,
        );
        for (control, (x, y, w, h)) in ended_buttons() {
            let hover = app.hover_rect(x, y, w, h);
            let label = match control {
                Control::Restart => tr3("REINICIAR", "RESTART", "REINICIAR"),
                _ => tr3("SAIR", "EXIT", "SALIR"),
            };
            ui.adapted_plate(
                x,
                y,
                w,
                h,
                Some(alpha(hex(GOLD), if hover { 0.96 } else { 0.72 })),
            );
            ui.text(
                label,
                x + w / 2.0,
                y + 26.0,
                16.0,
                hex(INK),
                Align::Center,
                true,
            );
        }
    }
    for (control, (x, y, w, h)) in button_rects() {
        let hover = app.hover_rect(x, y, w, h);
        let active_speed = matches!(control, Control::Speed(v) if (v - speed).abs() < 0.01);
        let disabled = finished && matches!(control, Control::Pause | Control::Step);
        let label = match control {
            Control::Pause => {
                if paused {
                    tr3("TOCAR", "PLAY", "REPRODUCIR")
                } else {
                    tr3("PAUSAR", "PAUSE", "PAUSA")
                }
            }
            Control::Resume => tr3("TOCAR", "PLAY", "REPRODUCIR"),
            Control::Speed(v) => speed_label(v),
            Control::Step => tr3("PASSO", "STEP", "PASO"),
            Control::Seek(_) => "",
            Control::Restart => tr3("REINICIAR", "RESTART", "REINICIAR"),
            Control::Exit => tr3("SAIR", "EXIT", "SALIR"),
        };
        if disabled {
            ui.rect(x, y, w, h, Color::new(0.16, 0.13, 0.24, 0.55));
            ui.text(
                label,
                x + w / 2.0,
                y + h / 2.0 + 5.5,
                16.0,
                hex("#6a6484"),
                Align::Center,
                true,
            );
            continue;
        }
        let lit = hover || active_speed;
        let fill = if active_speed {
            alpha(hex(GOLD), 0.3)
        } else if hover {
            alpha(hex(GOLD), 0.36)
        } else {
            Color::new(1.0, 1.0, 1.0, 0.08)
        };
        ui.rect(x, y, w, h, fill);
        ui.rect_lines(
            x,
            y,
            w,
            h,
            1.5,
            if lit { hex(GOLD) } else { alpha(WHITE, 0.25) },
        );
        ui.text(
            label,
            x + w / 2.0,
            y + h / 2.0 + 5.5,
            16.0,
            if active_speed { hex(GOLD) } else { hex(LIGHT) },
            Align::Center,
            true,
        );
    }
}
