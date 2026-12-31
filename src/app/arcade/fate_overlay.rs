use super::fate::Mood;
use super::App;
use crate::app::comic_cast::{Figure, Look};
use crate::comic::balloon::Caption;
use crate::comic::lettering::{sfx, Sfx};
use crate::comic::panel::Panel;
use crate::comic::{CREAM, INK};
use crate::gfx::*;
use crate::i18n::{fill, tr3};
use crate::poly;
use crate::ui::*;

const RESCUE_TICKS: i64 = 128;
const LEAVES_IN: f32 = 0.3;
const PANEL: Panel = Panel::new([
    (-40.0, 200.0),
    (486.0, 180.0),
    (432.0, 430.0),
    (-40.0, 446.0),
]);
const STANDING: i32 = 0;
const MOOD_TICKS: i32 = 190;
const FACE: f32 = 38.0;
const FACES: (f32, f32) = (44.0, 136.0);

fn rescue_line(who: usize) -> &'static str {
    match who % 4 {
        0 => tr3(
            "Eu disse que pagava a minha dívida!",
            "I said I would pay my debt!",
            "¡Dije que pagaría mi deuda!",
        ),
        1 => tr3(
            "Hoje não, {hero}! Levanta!",
            "Not today, {hero}! Get up!",
            "¡Hoy no, {hero}! ¡Levántate!",
        ),
        2 => tr3(
            "O chão chamou você. Eu cheguei antes.",
            "The floor called you. I got here first.",
            "El suelo te llamó. Yo llegué antes.",
        ),
        _ => tr3(
            "Você me levantou uma vez. Agora é a minha vez!",
            "You helped me up once. Now it is my turn!",
            "Tú me levantaste una vez. ¡Ahora me toca a mí!",
        ),
    }
}

fn mood_note(mood: Mood) -> &'static str {
    match mood {
        Mood::Provoked => tr3(
            "{rival} mordeu a provocação: bate mais forte e se protege pior.",
            "{rival} took the bait: hits harder and guards worse.",
            "{rival} cayó en la provocación: pega más fuerte y se protege peor.",
        ),
        Mood::Respected => tr3(
            "Duelo de honra: os dois começam com a energia cheia.",
            "A duel of honor: both start with full energy.",
            "Duelo de honor: ambos empiezan con la energía llena.",
        ),
        Mood::Silent => tr3(
            "{rival} não sabe o que pensar do seu silêncio e hesita.",
            "{rival} cannot read your silence and hesitates.",
            "{rival} no entiende tu silencio y duda.",
        ),
    }
}

impl App {
    pub(crate) fn fate_overlay(&mut self) {
        let Some(m) = self.session.as_ref().map(|session| &session.m) else {
            return;
        };
        let (oaths, now, state, time, round) = (
            m.oaths,
            m.game_time,
            m.round_state,
            m.round_time,
            m.round_no,
        );
        let allies = self.waiting_allies();
        if oaths.left + oaths.kept > 0 {
            if state == 0 {
                allies
                    .iter()
                    .for_each(|&ally| drop(self.comic_fighter(ally, STANDING)));
            }
            self.oath_faces(&allies, usize::from(oaths.kept));
        }
        if let Some(&ally) = usize::from(oaths.kept)
            .checked_sub(1)
            .and_then(|last| allies.get(last))
        {
            let age = now - oaths.kept_at;
            if (0..RESCUE_TICKS).contains(&age) {
                self.rescue_panel(ally, age as f32 / 60.0);
            }
        }
        let opening = round == 1 && (state == 1 || state == 2 && time < MOOD_TICKS);
        if let Some(mood) = self
            .arcade
            .as_ref()
            .filter(|_| opening)
            .and_then(|run| run.fate.mood.filter(|(at, _)| *at == run.index))
        {
            let rival = crate::registry::short_name(&self.reg.chars[self.sel.1].name);
            let note = fill(mood_note(mood.1), &[("rival", rival)]);
            let wide = self.ui.measure(&note, 19.0, false);
            Caption {
                text: &note,
                x: (VW - wide) / 2.0 - 12.0,
                y: 590.0,
                wide: wide + 8.0,
                size: 19.0,
            }
            .draw(&self.ui, if state == 1 { time as f32 / 60.0 } else { 1.0 });
        }
    }

    fn oath_faces(&mut self, allies: &[usize], kept: usize) {
        for (slot, &ally) in allies.iter().enumerate() {
            let (x, y) = (FACES.0 + slot as f32 * (FACE + 8.0), FACES.1);
            let gone = slot < kept;
            self.ui.rect(x - 3.0, y - 3.0, FACE + 6.0, FACE + 6.0, INK);
            self.face_tile(ally, x, y, FACE, if gone { 0.3 } else { 1.0 });
            self.ui.rect_lines(
                x,
                y,
                FACE,
                FACE,
                2.0,
                if gone {
                    alpha(WHITE, 0.3)
                } else {
                    hex("#7fe3c4")
                },
            );
        }
    }

    fn rescue_panel(&mut self, ally: usize, t: f32) {
        let calm = crate::tweaks::current().reduce_motion;
        let left = RESCUE_TICKS as f32 / 60.0 - t;
        let away = if left < LEAVES_IN && !calm {
            (1.0 - left / LEAVES_IN).powi(2) * -520.0
        } else {
            0.0
        };
        let panel = if calm {
            PANEL
        } else {
            PANEL.arriving(t, (-560.0, 30.0))
        }
        .moved(away, 0.0, 1.0);
        let color = rgb(self.reg.chars[ally].color);
        panel.drop_shadow(&self.ui);
        panel.fill(
            &self.ui,
            poly::lerp_c(CREAM, color, 0.35),
            poly::lerp_c(INK, color, 0.55),
        );
        set_clip(Some(&panel.screen(&self.ui)));
        let (cx, _) = panel.middle();
        let dash = if calm {
            0.0
        } else {
            (1.0 - (t / 0.35).min(1.0)).powi(3) * -300.0
        };
        self.comic_figure(
            &Figure {
                who: ally,
                pose: STANDING,
                x: cx + 96.0 + dash,
                bottom: 800.0,
                tall: 560.0,
                mirror: false,
                look: Look::Inked(WHITE),
            },
            t,
        );
        set_clip(None);
        panel.border(&self.ui, 5.0, INK);
        if away < 0.0 {
            return;
        }
        let name = crate::registry::short_name(&self.reg.chars[ally].name).to_uppercase();
        let size = self.fit_size(&name, 46.0, 22.0, 220.0);
        sfx(
            &self.ui,
            &Sfx {
                text: &name,
                x: 30.0,
                y: 232.0,
                size,
                slope: -0.05,
                fill: poly::lerp_c(color, CREAM, 0.45),
                edge: INK,
            },
            if calm { 9.0 } else { t * 1.6 - 0.15 },
        );
        let hero = crate::registry::short_name(&self.reg.chars[self.sel.0].name);
        let line = fill(rescue_line(ally), &[("hero", hero)]);
        Caption {
            text: &line,
            x: 30.0,
            y: 392.0,
            wide: 380.0,
            size: 21.0,
        }
        .draw(&self.ui, if calm { 9.0 } else { t - 0.3 });
    }

    pub(crate) fn draw_fate_strip(&mut self, t: f32) {
        let Some(run) = self.arcade.as_ref().filter(|_| self.offers_the_throne()) else {
            return;
        };
        let (attack, life) = (
            run.fate.attack(),
            run.fate.life(self.arcade_boss_phase() > 0),
        );
        let allies = self.waiting_allies();
        if t <= 0.0 {
            return;
        }
        let (mint, mut y) = (hex("#7fe3c4"), 20.0);
        if !allies.is_empty() {
            let text = tr3("JURARAM AJUDAR", "SWORN TO HELP", "JURARON AYUDAR");
            let label = self.ui.measure(text, 17.0, true) + 34.0;
            let wide = label + allies.len() as f32 * 34.0 + 10.0;
            Panel::strip(&self.ui, (26.0 + wide / 2.0, y), (wide / 2.0, 34.0), mint);
            self.ui
                .text(text, 44.0, y + 23.0, 17.0, INK, Align::Left, true);
            for (slot, &ally) in allies.iter().enumerate() {
                let x = 26.0 + label + slot as f32 * 34.0;
                self.face_tile(ally, x, y + 3.0, 28.0, 1.0);
                self.ui.rect_lines(x, y + 3.0, 28.0, 28.0, 2.0, INK);
            }
            y += 42.0;
        }
        for (gain, what) in [
            (attack, tr3("ATAQUE", "ATTACK", "ATAQUE")),
            (life, tr3("VIDA", "LIFE", "VIDA")),
        ]
        .into_iter()
        .filter(|(gain, _)| *gain != 0)
        {
            let text = format!("{what} {gain:+}%");
            let wide = self.ui.measure(&text, 16.0, true) + 34.0;
            Panel::strip(&self.ui, (26.0 + wide / 2.0, y), (wide / 2.0, 28.0), mint);
            self.ui
                .text(&text, 43.0, y + 20.0, 16.0, INK, Align::Left, true);
            y += 35.0;
        }
    }
}
