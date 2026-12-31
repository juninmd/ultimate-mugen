use super::*;
use crate::comic::lettering::{sfx, Sfx};
use crate::comic::{hash, INK};
use crate::i18n::tr3;
use crate::nemesis::{lines, names};
use crate::poly;
use ume_engine::matchs::{Grudge, Match, Technique, GRUDGE_KIND, GRUDGE_WINDUP};
use ume_engine::stage_objects::{Course, Danger};

const HATE: Color = Color::new(0.95, 0.1, 0.16, 1.0);
const EMBER: Color = Color::new(1.0, 0.62, 0.22, 1.0);
const HEAL: Color = Color::new(0.45, 1.0, 0.5, 1.0);
const SPIKES: usize = 4;
const INTRODUCED: i32 = 210;
const PLATE: (f32, f32) = (1236.0, 109.0);

struct Lens<'a> {
    app: &'a App,
    m: &'a Match,
    unit: f32,
}

impl Lens<'_> {
    fn point(&self, x: f32, y: f32) -> Vec2 {
        self.app.g.shown(self.m, x, y)
    }

    fn wave(&self, danger: &Danger, way: f32) {
        let grown = (danger.age as f32 / 8.0).min(1.0);
        let flicker = (self.m.game_time / 3) as f32;
        let layer = |grow: f32, color: Color| {
            for spike in 0..SPIKES {
                let behind = spike as f32 * 8.5;
                let tall = (danger.height + 8.0)
                    * (1.0 - spike as f32 * 0.2)
                    * grown
                    * (0.86 + 0.28 * hash(flicker + spike as f32 * 3.1));
                let foot = danger.x - way * behind;
                let shape = [
                    (-7.0 - grow, grow),
                    (2.0 + way * 6.0, -tall - grow * 2.4),
                    (7.0 + grow, grow),
                ];
                poly::solid(
                    &shape.map(|(dx, dy)| self.point(foot + dx, danger.lane + dy)),
                    color,
                );
            }
        };
        layer(2.0, INK);
        layer(0.0, HATE);
        layer(-3.0, EMBER);
    }

    fn shard(&self, danger: &Danger) {
        let s = self.unit;
        let floor = self.point(danger.x, danger.lane);
        let near = danger.warning();
        if danger.warn > 0 {
            let wide = (danger.half_width + 6.0) * s;
            draw_ellipse(
                floor.x,
                floor.y,
                wide,
                wide * 0.32,
                0.0,
                Color::new(HATE.r, HATE.g, HATE.b, 0.3 + 0.25 * near),
            );
            draw_ellipse(
                floor.x,
                floor.y,
                wide * near,
                wide * near * 0.32,
                0.0,
                Color::new(0.1, 0.0, 0.02, 0.6),
            );
        }
        if !danger.in_sight() {
            return;
        }
        let fade = 1.0 - (danger.age as f32 / 26.0).clamp(0.0, 1.0);
        let tip = danger.lane + danger.lift();
        for (grow, color) in [(2.0, INK), (0.0, HATE), (-2.6, EMBER)] {
            let blade = [
                (0.0, 4.0 + grow),
                (6.0 + grow, -14.0),
                (3.0 + grow * 0.6, -62.0 - grow),
                (-3.0 - grow * 0.6, -62.0 - grow),
                (-6.0 - grow, -14.0),
            ];
            poly::solid(
                &blade.map(|(dx, dy)| self.point(danger.x + dx, tip + dy)),
                Color { a: fade, ..color },
            );
        }
    }

    fn windup(&self, i: usize, technique: Technique) {
        let f = &self.m.fighters[i];
        let k = (f.state_time as f32 / GRUDGE_WINDUP as f32).clamp(0.0, 1.0);
        let color = if technique == Technique::LastBreath {
            HEAL
        } else {
            HATE
        };
        let tall = f.def.c("size.height", 60.0) as f32 * f.lscl;
        let at = self.point(f.pos.x, f.pos.y + f.lane - tall * 0.5);
        let s = self.unit;
        for (ring, wide) in [(1.0 - k, 0.9), ((1.4 - k).max(0.0), 0.5)] {
            draw_circle_lines(
                at.x,
                at.y,
                (14.0 + 62.0 * ring) * s,
                2.4 * s * wide,
                Color {
                    a: 0.35 + 0.6 * k,
                    ..color
                },
            );
        }
        let ui = &self.app.ui;
        let head = ui.to_virtual(self.point(f.pos.x, f.pos.y + f.lane - tall - 30.0));
        let (name, _) = lines::technique(technique);
        let wide = ui.measure(name, 34.0, true);
        let x = (head.x - wide * 0.5).clamp(24.0, VW - wide - 24.0);
        sfx(
            ui,
            &Sfx {
                text: name,
                x,
                y: head.y.clamp(200.0, 640.0),
                size: 34.0,
                slope: -0.04,
                fill: color,
                edge: INK,
            },
            f.state_time as f32 / 40.0,
        );
    }

    fn eye(&self, i: usize) {
        let f = &self.m.fighters[i];
        let Some(Some(head)) = self
            .app
            .nemesis
            .heads
            .get(&f.def.id)
            .filter(|_| matches!(f.anim_real, 0 | 20 | 21 | 195 | 196))
        else {
            return;
        };
        let k = f.lscl;
        let ui = &self.app.ui;
        let at = ui.to_virtual(self.point(
            f.pos.x + head.x * k * f.facing,
            f.pos.y + f.lane + head.y * k,
        ));
        mark::glare(
            ui,
            (at.x, at.y),
            head.half * k * self.unit / ui.s * 0.8,
            f.facing < 0.0,
            ui.t,
        );
    }
}

impl App {
    pub(crate) fn nemesis_overlay(&mut self) {
        let Some(session) = self.session.as_ref() else {
            return;
        };
        let Some(grudge) = session.m.grudge else {
            return;
        };
        let Some(i) = session.m.grudge_index() else {
            return;
        };
        let def = session.m.fighters[i].def.clone();
        self.nemesis_head(&def);
        let Some(session) = self.session.as_ref() else {
            return;
        };
        let m = &session.m;
        let unit = (self.g.shown(m, 10.0, 0.0).x - self.g.shown(m, 0.0, 0.0).x) / 10.0;
        let lens = Lens { app: self, m, unit };
        for danger in m
            .objects
            .dangers
            .iter()
            .filter(|danger| danger.kind == GRUDGE_KIND)
        {
            match danger.course {
                Course::Rolls { speed, .. } => lens.wave(danger, speed.signum()),
                Course::Falls => lens.shard(danger),
            }
        }
        if m.fighters[i].alive {
            lens.eye(i);
            if let Some(technique) = grudge.winding {
                lens.windup(i, technique);
            }
        }
        let nemesis = self
            .nemesis_entry(session, i)
            .and_then(|who| self.nemesis.kept.of(self.nemesis_id(who)));
        if m.lanes.active {
            self.nemesis_street_tag(m, i, nemesis);
            self.nemesis_introduction(&grudge, nemesis);
        } else {
            self.nemesis_plate(&grudge, nemesis);
        }
    }

    fn nemesis_plate(&self, grudge: &Grudge, nemesis: Option<&Nemesis>) {
        let title = nemesis.map_or(String::new(), |nemesis| {
            format!(" · \u{201c}{}\u{201d}", names::shown(&nemesis.epithet))
        });
        let text = if self.meets_the_usurper() {
            tr3(
                "USURPADOR DO TRONO",
                "USURPER OF THE THRONE",
                "USURPADOR DEL TRONO",
            )
            .to_string()
        } else {
            format!("{} {}{title}", lines::title(), grudge.rule.level)
        };
        let wide = self.ui.measure(&text, 17.0, true) + 30.0;
        let (right, y) = PLATE;
        crate::comic::panel::Panel::strip(
            &self.ui,
            (right - wide * 0.5, y),
            (wide * 0.5, 25.0),
            HATE,
        );
        self.ui.text(
            &text,
            right - wide * 0.5,
            y + 18.5,
            17.0,
            poly::lerp_c(INK, HATE, 0.45),
            Align::Center,
            true,
        );
    }

    fn nemesis_street_tag(&self, m: &Match, i: usize, nemesis: Option<&Nemesis>) {
        let f = &m.fighters[i];
        if !f.alive {
            return;
        }
        let tall = f.def.c("size.height", 60.0) as f32 * f.lscl + 26.0;
        let at = self
            .ui
            .to_virtual(self.g.shown(m, f.pos.x, f.pos.y + f.lane - tall));
        let name = nemesis.map_or_else(
            || lines::title().to_string(),
            |nemesis| nemesis.name.to_uppercase(),
        );
        let (x, y) = (at.x.clamp(80.0, VW - 80.0), at.y.max(150.0));
        self.ui
            .text_bold(&name, x, y - 8.0, 19.0, HATE, INK, Align::Center);
        let (wide, ratio) = (96.0, (f.life / f.life_max.max(1.0)).clamp(0.0, 1.0));
        self.ui
            .rect(x - wide * 0.5 - 2.5, y - 2.5, wide + 5.0, 12.0, INK);
        self.ui.rect(
            x - wide * 0.5,
            y,
            wide,
            7.0,
            Color::new(0.25, 0.05, 0.08, 1.0),
        );
        self.ui.rect(x - wide * 0.5, y, wide * ratio, 7.0, HATE);
    }

    fn nemesis_introduction(&self, grudge: &Grudge, nemesis: Option<&Nemesis>) {
        let Some(nemesis) = nemesis.filter(|_| grudge.age < INTRODUCED) else {
            return;
        };
        let t = grudge.age as f32 / 60.0;
        let hero = crate::registry::short_name(&self.reg.chars[self.sel.0].name);
        let line = lines::ambush(nemesis, hero, &self.player_char_id());
        let title = nemesis.full_name().to_uppercase();
        let size = self.fit_size(&title, 44.0, 24.0, 620.0);
        let x = VW * 0.5 - self.ui.measure(&title, size, true) * 0.5;
        sfx(
            &self.ui,
            &Sfx {
                text: &title,
                x,
                y: 604.0,
                size,
                slope: -0.02,
                fill: EMBER,
                edge: INK,
            },
            t * 1.4,
        );
        let caption = crate::comic::balloon::Caption {
            text: &line,
            x: VW * 0.5 - 250.0,
            y: 620.0,
            wide: 480.0,
            size: 21.0,
        };
        caption.draw(&self.ui, t - 0.4);
    }
}
