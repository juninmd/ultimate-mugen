use super::*;
use crate::controls::Glyphs;
use crate::i18n::tr3;
use crate::keybinds::label;
use crate::tutorial::{notation, Lesson, Sample, LESSONS};
fn lesson_text(lesson: Lesson) -> (&'static str, &'static str, &'static str) {
    match lesson {
        Lesson::Move => (
            "Mova-se para frente ou para trás",
            "Move forward or back",
            "Muévete hacia adelante o atrás",
        ),
        Lesson::Block => (
            "Segure para trás para defender",
            "Hold back to block",
            "Mantén atrás para defender",
        ),
        Lesson::Attack => (
            "Aperte um soco ou chute",
            "Press a punch or a kick",
            "Pulsa un puño o una patada",
        ),
        Lesson::Special => (
            "Use o botão de especial",
            "Use the special button",
            "Usa el botón de especial",
        ),
        Lesson::Charge => (
            "Segure o botão de carregar ki",
            "Hold the ki charge button",
            "Mantén el botón de cargar ki",
        ),
        Lesson::Transform => (
            "Transforme-se pela roda",
            "Transform with the wheel",
            "Transfórmate con la rueda",
        ),
        Lesson::Super => (
            "Solte o super: especial 1 + especial 2",
            "Fire the super: special 1 + special 2",
            "Lanza el súper: especial 1 + especial 2",
        ),
    }
}
impl App {
    fn tutorial_key(&self, slot: usize, touch: &'static str) -> String {
        match self.c.glyphs {
            Glyphs::Keyboard => label(self.c.keys.slots[0][slot]).to_string(),
            Glyphs::Touch | Glyphs::Pad(_) => touch.to_string(),
        }
    }
    fn tutorial_hint(&self, lesson: Lesson) -> String {
        let (pt, en, es) = match lesson {
            Lesson::Move => (
                "Setas ou direcional, por um instante".to_string(),
                "Arrows or d-pad, for a moment".to_string(),
                "Flechas o cruceta, un instante".to_string(),
            ),
            Lesson::Block => (
                "Para longe do rival, sem soltar".to_string(),
                "Away from the rival, keep holding".to_string(),
                "Lejos del rival, sin soltar".to_string(),
            ),
            Lesson::Attack => {
                let (a, b) = (self.tutorial_key(4, "LP"), self.tutorial_key(7, "LK"));
                (
                    format!("{a} soco fraco · {b} chute fraco"),
                    format!("{a} light punch · {b} light kick"),
                    format!("{a} puño débil · {b} patada débil"),
                )
            }
            Lesson::Special => {
                let key = self.tutorial_key(10, "ESP");
                (
                    format!("Botão {key}, sem comando de direção"),
                    format!("Button {key}, no direction command"),
                    format!("Botón {key}, sin comando de dirección"),
                )
            }
            Lesson::Charge => {
                let key = self.tutorial_key(15, "CHG");
                (
                    format!("Segure {key}: a barra enche (o treino começa cheio; recarregue assim)"),
                    format!("Hold {key}: the meter fills (training starts full; refill like this)"),
                    format!("Mantén {key}: la barra se llena (el entrenamiento empieza lleno; recarga así)"),
                )
            }
            Lesson::Transform => {
                let key = self.tutorial_key(13, "DESP.");
                (
                    format!("Segure {key}, aponte uma forma e solte"),
                    format!("Hold {key}, aim at a form and release"),
                    format!("Mantén {key}, apunta a una forma y suelta"),
                )
            }
            Lesson::Super => {
                let (a, b) = (self.tutorial_key(10, "ESP"), self.tutorial_key(11, "SUPER"));
                (
                    format!("{a} + {b} juntos, gastando barra"),
                    format!("{a} + {b} together, spending meter"),
                    format!("{a} + {b} juntos, gastando barra"),
                )
            }
        };
        tr3(&pt, &en, &es).to_string()
    }
    pub(super) fn tutorial_step(&mut self, dt: f32) {
        if self.mode != Mode::Training || self.replaying.is_some() || self.tutorial.is_none() {
            return;
        }
        let Some(s) = self.session.as_ref().filter(|s| !s.paused) else {
            return;
        };
        let Some(me) = s.m.roots().find(|f| f.side == 0) else {
            return;
        };
        let sample = Sample {
            bits: s.inputs.last().map_or(0, |(bits, _)| *bits),
            facing: me.facing,
            form: me.form,
            power: me.power,
        };
        let Some(tracker) = self.tutorial.as_mut() else {
            return;
        };
        tracker.tick(dt);
        if tracker.observe(sample, dt * 60.0) {
            self.audio.sfx("select");
        }
    }
    pub(super) fn tutorial_draw(&self) {
        let Some(tracker) = self.tutorial.as_ref() else {
            return;
        };
        if self.mode != Mode::Training || self.replaying.is_some() {
            return;
        }
        let Some(s) = self.session.as_ref().filter(|s| !s.paused) else {
            return;
        };
        let (w, h) = (470.0, 92.0);
        let x = (VW - w) / 2.0;
        let y = s.vfx.below_banners(if self.c.touch.enabled {
            232.0
        } else {
            super::trials_hud::TOP
        });
        self.ui.hud_card((x, y, w, h), hex("#3ddc97"), 1.0);
        let title = format!(
            "{} {}/{}",
            tr3("TUTORIAL", "TUTORIAL", "TUTORIAL"),
            (tracker.lesson + 1).min(LESSONS.len()),
            LESSONS.len()
        );
        self.ui.text(
            &title,
            x + 18.0,
            y + 24.0,
            15.0,
            hex("#c3caf0"),
            Align::Left,
            true,
        );
        let bits = s.inputs.last().map_or(0, |(bits, _)| *bits);
        self.ui.text(
            &notation(bits),
            x + w - 18.0,
            y + 24.0,
            16.0,
            hex("#7dffb0"),
            Align::Right,
            true,
        );
        let Some(lesson) = tracker.current() else {
            self.ui.text(
                tr3(
                    "TUTORIAL CONCLUÍDO — bom treino!",
                    "TUTORIAL COMPLETE — happy training!",
                    "¡TUTORIAL COMPLETADO — buen entrenamiento!",
                ),
                x + 18.0,
                y + 56.0,
                20.0,
                hex("#7dffb0"),
                Align::Left,
                true,
            );
            self.ui.text(
                tr3(
                    "Pause para desligar o tutorial",
                    "Pause to turn the tutorial off",
                    "Pausa para apagar el tutorial",
                ),
                x + 18.0,
                y + 78.0,
                15.0,
                hex("#c3caf0"),
                Align::Left,
                false,
            );
            return;
        };
        let (pt, en, es) = lesson_text(lesson);
        self.ui.text(
            tr3(pt, en, es),
            x + 18.0,
            y + 54.0,
            21.0,
            hex("#ffcc33"),
            Align::Left,
            true,
        );
        self.ui.text(
            &self.tutorial_hint(lesson),
            x + 18.0,
            y + 78.0,
            15.0,
            hex("#c3caf0"),
            Align::Left,
            false,
        );
        if tracker.flash > 0.0 {
            self.ui.text(
                tr3("LIÇÃO CUMPRIDA!", "LESSON CLEAR!", "¡LECCIÓN COMPLETADA!"),
                x + w - 18.0,
                y + 54.0,
                15.0,
                hex("#7dffb0"),
                Align::Right,
                true,
            );
        }
        self.ui.rect(
            x + 18.0,
            y + h - 7.0,
            w - 36.0,
            3.0,
            Color::new(1.0, 1.0, 1.0, 0.15),
        );
        self.ui.rect(
            x + 18.0,
            y + h - 7.0,
            (w - 36.0) * tracker.progress(),
            3.0,
            hex("#3ddc97"),
        );
    }
}
