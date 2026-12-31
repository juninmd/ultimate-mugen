use super::*;

const READ_SECS: f32 = 2.6;

impl App {
    pub(super) async fn vs(&mut self, dt: f32) {
        if arcade::versus_back_cancels_arcade(self.mode) && self.c.pressed(nav::BACK) {
            self.screen = self.arcade_cancel_to_select();
            return;
        }
        let Screen::Vs { t, step } = &mut self.screen else {
            return;
        };
        let before = *t;
        *t += dt;
        let (t, step_v) = (*t, *step);
        self.play_vs_impact(before, t);
        // work for the step labelled on the previous frame (that frame is still on screen while we block)
        let mut step_now = step_v;
        let total = self.load_total();
        if t > dt * 1.5 && step_v < total {
            match self.load_step(step_v, false).await {
                Err(e) => {
                    self.abort_load(e);
                    return;
                }
                Ok(true) => {
                    step_now = step_v + 1;
                    self.audio
                        .sfx(if step_now >= total { "load" } else { "tick" });
                    if let Screen::Vs { step, .. } = &mut self.screen {
                        *step = step_now;
                    }
                }
                Ok(false) => {}
            }
        }
        let ready = step_now >= total;
        if self.story_shows_stage_card() {
            self.draw_story_stage_card(t);
        } else {
            self.draw_versus(t);
            self.draw_versus_burst(t);
            self.draw_story_boss_tag(t);
            self.draw_arcade_ladder_bar(t);
            self.draw_fate_strip(t - 0.4);
        }
        if !ready {
            self.holo_chips(step_now, 10.0, 50.0, 62.0);
            let within = if step_now + 1 == total {
                self.warm_progress()
            } else {
                0.0
            };
            self.ui.progress_bar(
                440.0,
                75.0,
                400.0,
                (step_now as f32 + within) / total as f32,
                &self.load_label(step_now),
            );
        } else {
            let blink = 0.55 + 0.45 * (self.ui.t * 6.0).sin().abs();
            self.ui.text(
                crate::i18n::tr3(
                    "PRONTO · PRESSIONE QUALQUER TECLA",
                    "READY · PRESS ANY KEY",
                    "LISTO · PULSA UNA TECLA",
                ),
                640.0,
                104.0,
                18.0,
                Color::new(1.0, 0.8, 0.2, blink),
                Align::Center,
                true,
            );
            if t > READ_SECS
                || self.c.pressed(nav::OK | nav::START)
                || is_mouse_button_pressed(MouseButton::Left)
            {
                self.finish_fight().await;
            }
        }
    }

    /// Synchronous variant (screenshot tour, rematch): runs every loading step back to back.
    /// The sprite warm-up is the one step that is paid over several frames here: it copies 1 MiB per
    /// frame, yielding between chunks, so a rematch or a netplay start does not freeze the window for
    /// the hundreds of milliseconds a full fighter upload takes.
    pub async fn start_fight(&mut self) {
        let total = self.load_total();
        for st in 0..total {
            if st + 1 == total {
                while !self.warm_step() {
                    self.ui.begin();
                    let progress = (st as f32 + self.warm_progress()) / total as f32;
                    self.holo_loading_screen(st, progress, &self.load_label(st));
                    next_frame().await;
                }
                continue;
            }
            loop {
                match self.load_step(st, false).await {
                    Ok(true) => break,
                    Ok(false) => {
                        self.ui.begin();
                        self.holo_loading_screen(
                            st,
                            (st as f32 + 0.5) / total as f32,
                            &self.load_label(st),
                        );
                        next_frame().await;
                    }
                    Err(e) => {
                        self.abort_load(e);
                        return;
                    }
                }
            }
        }
        self.finish_fight().await;
    }

    pub(super) async fn finish_fight(&mut self) {
        let Some(sess) = self.pending.sess.take() else {
            self.screen = Screen::Menu {
                cur: menu_return::slot(),
            };
            return;
        };
        let music = super::music_pick::resolve(sess.stage.music);
        let bgm = if super::music_pick::picked().is_some() {
            None
        } else {
            self.reg
                .stages
                .get(self.sel.2)
                .and_then(|stage| crate::tweaks::track_for(&stage.id))
                .or_else(|| sess.stage.bgm.clone())
                .or_else(|| self.market.pick_track())
        };
        // DualShock/DualSense lightbars: P1 blue, P2 red
        self.c.pads.set_light(0, [30, 90, 255]);
        self.c.pads.set_light(1, [255, 40, 60]);
        if self.mode == Mode::TimeAttack {
            let name = self
                .reg
                .chars
                .get(self.sel.0)
                .map(|c| c.name.clone())
                .unwrap_or_default();
            self.time_attack_best_ms = crate::modes::time_attack::load_best_ms(&name);
            self.time_attack_last_ms = None;
        } else {
            self.time_attack_best_ms = None;
            self.time_attack_last_ms = None;
        }
        self.session = Some(sess);
        self.apply_training_speed();
        self.screen = Screen::Fight;
        self.audio.reset_bgm();
        if let Some(b) = bgm.as_ref() {
            self.audio.register_music_file("stage", b.0.clone(), b.1);
        }
        let custom = match bgm {
            Some(b) => self.audio.play_music_file(&b.0, b.1).await,
            None => false,
        };
        if !custom {
            self.audio.play_music(music).await;
        }
    }
}

impl App {
    fn draw_versus_burst(&self, t: f32) {
        let since = t - 0.45;
        if since > 0.0 && since < 0.7 {
            let p = (since / 0.7).clamp(0.0, 1.0);
            let p = 1.0 - (1.0 - p).powi(3);
            let fade = 1.0 - p;
            draw_circle_lines(
                self.ui.x(super::vs_lightning::VS_AT.0),
                self.ui.y(super::vs_lightning::VS_AT.1),
                (90.0 + p * 760.0) * self.ui.s,
                (2.0 + 14.0 * fade) * self.ui.s,
                Color::new(1.0, 0.9, 0.6, 0.9 * fade),
            );
        }
        let slash = (since / 0.35).clamp(0.0, 1.0);
        if since > 0.0 && slash < 1.0 {
            let e = 1.0 - (1.0 - slash).powi(3);
            let x = -300.0 + e * 1500.0;
            self.ui.quad(
                [
                    vec2(x, 0.0),
                    vec2(x + 26.0, 0.0),
                    vec2(x - 214.0, VH),
                    vec2(x - 240.0, VH),
                ],
                Color::new(1.0, 0.95, 0.8, 0.85 * (1.0 - slash)),
            );
        }
    }
}
