use crate::gfx::*;
use crate::poly;
use crate::ui::{Align, Ui};
use ume_engine::matchs::{AnnounceKind, Match, BASE_H, BASE_W};

mod support;
use support::{announce_key, fit, side_life_pct, side_received_damage, winner_side};

const SHOW: f32 = 78.0;
const FADE_IN: f32 = 6.0;
const FADE_OUT: f32 = 14.0;
const BOX_W: f32 = 260.0;
const BOX_H: f32 = 34.0;

#[derive(Clone, Copy)]
struct Banner {
    label: &'static str,
    sub: &'static str,
    accent: Color,
    side: i32,
    time: f32,
    total: f32,
}

#[derive(Default)]
pub(super) struct Hype {
    round: i32,
    first_hit_seen: bool,
    counter_mark: [i32; 2],
    seen_announce: u64,
    banner: Option<Banner>,
}

impl Hype {
    pub(super) fn draw<P, O>(&mut self, ui: &Ui, p: &P, outlined: &O, s: f32, gt: f32, m: &Match)
    where
        P: Fn(f32, f32) -> Vec2,
        O: Fn(&str, f32, f32, f32, Color, Align),
    {
        self.observe(m);
        let Some(mut b) = self.banner else {
            return;
        };
        b.time -= 1.0;
        let (t, total) = (b.time, b.total);
        self.banner = if t > 0.0 { Some(b) } else { None };
        let a = ((total - t) / FADE_IN).clamp(0.0, 1.0) * (t / FADE_OUT).clamp(0.0, 1.0);
        if a <= 0.0 {
            return;
        }
        let slide = (1.0 - ((total - t) / FADE_IN).clamp(0.0, 1.0)).powi(2) * 10.0;
        let (cx, cy) = (BASE_W * 0.5 + b.side as f32 * 18.0, BASE_H * 0.24 + slide);
        let (hw, hh, lean) = (BOX_W * 0.5, BOX_H * 0.5, 8.0);
        let plate = [
            p(cx - hw, cy - hh),
            p(cx + hw - lean, cy - hh),
            p(cx + hw, cy + hh),
            p(cx - hw + lean, cy + hh),
        ];
        poly::solid(&plate, Color::new(0.02, 0.02, 0.07, 0.78 * a));
        let stripe = [
            p(cx - hw, cy - hh),
            p(cx - hw + 4.0, cy - hh),
            p(cx - hw + 4.0 + lean, cy + hh),
            p(cx - hw + lean, cy + hh),
        ];
        poly::solid(&stripe, poly::with_a(b.accent, 0.95 * a));
        let pulse = 0.72 + 0.28 * (gt * 10.0).sin().abs();
        for y in [-hh, hh] {
            let edge = [
                p(cx - hw + 6.0, cy + y),
                p(cx + hw - lean, cy + y),
                p(cx + hw - lean + 1.0, cy + y + 0.7),
                p(cx - hw + 5.2, cy + y + 0.7),
            ];
            poly::solid(&edge, poly::with_a(b.accent, 0.55 * pulse * a));
        }
        outlined(
            b.label,
            cx + 2.0,
            cy + 2.0,
            13.0,
            Color::new(1.0, 1.0, 1.0, a),
            Align::Center,
        );
        let sub_size = fit(ui, b.sub, 5.8, (BOX_W - 30.0) * s, s);
        outlined(
            b.sub,
            cx + 2.0,
            cy + 13.0,
            sub_size,
            Color::new(b.accent.r, b.accent.g, b.accent.b, 0.95 * a),
            Align::Center,
        );
    }

    fn observe(&mut self, m: &Match) {
        if m.round_no != self.round {
            self.round = m.round_no;
            self.first_hit_seen = false;
            self.counter_mark = [0; 2];
            self.seen_announce = 0;
            self.banner = None;
        }
        if !self.first_hit_seen {
            if let Some(side) = m.first_attack {
                self.first_hit_seen = true;
                self.push(Banner {
                    label: crate::i18n::tr3("PRIMEIRO GOLPE!", "FIRST HIT!", "¡PRIMER GOLPE!"),
                    sub: crate::i18n::tr3(
                        "Saiu na frente",
                        "Drew first blood",
                        "Tomó la delantera",
                    ),
                    accent: Color::new(0.45, 0.95, 1.0, 1.0),
                    side: if side == 0 { -1 } else { 1 },
                    time: SHOW,
                    total: SHOW,
                });
            }
        }
        for f in m.roots() {
            let side = f.side.min(1);
            if f.move_countered > 0 && f.hit_count != 0 && f.hit_count != self.counter_mark[side] {
                self.counter_mark[side] = f.hit_count;
                self.push(Banner {
                    label: crate::i18n::tr3("CONTRA-ATAQUE!", "COUNTER HIT!", "¡CONTRAATAQUE!"),
                    sub: crate::i18n::tr3("Leitura perfeita", "Perfect read", "Lectura perfecta"),
                    accent: Color::new(1.0, 0.55, 0.2, 1.0),
                    side: if side == 0 { -1 } else { 1 },
                    time: SHOW,
                    total: SHOW,
                });
            } else if f.hit_count != self.counter_mark[side] && f.move_countered <= 0 {
                self.counter_mark[side] = f.hit_count;
            }
        }
        if let Some(a) = &m.announce {
            let key = announce_key(a.kind, a.total, &a.text);
            if key != self.seen_announce {
                self.seen_announce = key;
                self.on_announce(m, a.kind, &a.text);
            }
        }
    }

    fn on_announce(&mut self, m: &Match, kind: AnnounceKind, text: &str) {
        match kind {
            AnnounceKind::Ko => {
                if text.starts_with("DOUBLE") {
                    return;
                }
                let Some(side) = winner_side(m) else {
                    return;
                };
                let life_pct = side_life_pct(m, side);
                if m.timer > 0 && m.timer <= 600 {
                    self.push(Banner {
                        label: crate::i18n::tr3(
                            "NO ÚLTIMO SEGUNDO!",
                            "LAST SECOND!",
                            "¡EN EL ÚLTIMO SEGUNDO!",
                        ),
                        sub: crate::i18n::tr3(
                            "Decisão no limite",
                            "Decided at the brink",
                            "Decidido al límite",
                        ),
                        accent: Color::new(1.0, 0.85, 0.2, 1.0),
                        side: if side == 0 { -1 } else { 1 },
                        time: SHOW + 10.0,
                        total: SHOW + 10.0,
                    });
                } else if life_pct <= 0.25 {
                    self.push(Banner {
                        label: crate::i18n::tr3("VIRADA!", "COMEBACK!", "¡REMONTADA!"),
                        sub: crate::i18n::tr3(
                            "Voltou do abismo",
                            "Clawed back from the brink",
                            "Volvió desde el borde",
                        ),
                        accent: Color::new(0.4, 1.0, 0.55, 1.0),
                        side: if side == 0 { -1 } else { 1 },
                        time: SHOW + 10.0,
                        total: SHOW + 10.0,
                    });
                }
            }
            AnnounceKind::Win => {
                if text == "DRAW" {
                    return;
                }
                let Some(side) = winner_side(m) else {
                    return;
                };
                if side_received_damage(m, side) <= 0.0 && m.round_time > 120 {
                    self.push(Banner {
                        label: crate::i18n::tr3("PERFEITO!", "PERFECT!", "¡PERFECTO!"),
                        sub: crate::i18n::tr3(
                            "Vitória impecável",
                            "Flawless victory",
                            "Victoria impecable",
                        ),
                        accent: Color::new(0.85, 0.95, 1.0, 1.0),
                        side: if side == 0 { -1 } else { 1 },
                        time: SHOW + 16.0,
                        total: SHOW + 16.0,
                    });
                }
            }
            _ => {}
        }
    }

    fn push(&mut self, b: Banner) {
        self.banner = Some(b);
    }
}

#[cfg(test)]
#[path = "hype_tests.rs"]
mod tests;
