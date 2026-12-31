use super::*;

mod focus_pause;
pub(crate) mod training_speed;
pub(crate) mod training_step;

impl App {
    pub(super) async fn fight(&mut self, dt: f32) {
        if self.attract_running() {
            return;
        }
        self.simple_controls_sync();
        if self.photo.is_some() {
            return self.photo_frame(dt);
        }
        let seek_ran = crate::app::replay_seek::apply(self).await;
        let replaying = self.replaying.is_some();
        if replaying && self.c.pressed(nav::BACK) {
            self.leave_replay();
            return;
        }
        if self.ghost.is_some()
            && self.session.as_ref().is_some_and(|s| !s.paused)
            && self.c.pressed(nav::BACK)
        {
            self.leave_ghost();
            return;
        }
        if replaying && crate::app::replay_transport::keys(self) {
            return;
        }
        let replay_total = if replaying {
            self.replaying.as_ref().map(|r| r.rec.len()).unwrap_or(0)
        } else {
            0
        };
        self.training_snapshot_hotkeys();
        self.training_speed_hotkey();
        let Some(s) = self.session.as_mut() else {
            self.screen = Screen::Menu {
                cur: menu_return::slot(),
            };
            return;
        };
        s.hud.training_speed_label = training_speed::label(self.training_speed);
        if self.c.pressed(nav::AUX) {
            s.r.debug = !s.r.debug;
            self.debug_boxes = s.r.debug;
            crate::hud::debug_panel::set(s.r.debug);
            if !s.r.debug {
                crate::session::debug_ctrl::reset();
            }
        }
        crate::session::debug_ctrl::handle_fight_keys(s, replaying, &mut self.c, &mut self.audio);
        let pause_btn = if replaying {
            false
        } else {
            (self.c.pressed(nav::START)
                && !is_key_down(self.c.keys.slots[0][15])
                && !is_key_pressed(KeyCode::Enter)
                && !is_key_pressed(KeyCode::KpEnter))
                || (is_key_pressed(KeyCode::Escape)
                    && focus_pause::escape_toggles_pause(s.paused, self.pause.confirm.is_some()))
                || is_key_pressed(KeyCode::P)
                || (!s.paused && is_key_pressed(KeyCode::Enter))
        };
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        let online = s.net.is_some();
        #[cfg(any(target_os = "android", target_os = "ios"))]
        let online = false;
        let focus_pause = focus_pause::should_pause(focus_lost(), s.paused, replaying, online);
        let (paused, accept_nav) = pause_step(s.paused, pause_btn || focus_pause);
        if pause_btn || focus_pause {
            self.pause.reset();
            self.audio.sfx(if paused { "pause" } else { "select" });
        }
        s.paused = paused;
        if paused && is_key_pressed(KeyCode::C) && crate::photo::allowed(s) {
            self.photo = Some(crate::photo::Photo::new());
            self.audio.sfx("select");
            return;
        }
        if training_step::can_step(
            s.m.training,
            s.paused,
            replaying,
            self.pause.confirm.is_some(),
        ) && is_key_pressed(KeyCode::Period)
        {
            let label = training_step::step(s, &mut self.c, &mut self.audio);
            self.pause.toast = Some((label, training_step::TOAST_SECONDS));
        }
        if s.m.training && !s.paused && !replaying && is_key_pressed(KeyCode::Backspace) {
            s.training_reset();
            self.audio.sfx("select");
        }
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        if s.net.is_some() {
            s.paused = false;
        }
        if is_key_pressed(KeyCode::Tab) && !s.paused && !replaying {
            if self.mode == Mode::Watch {
                self.pause.toast = Some((
                    super::simple_hud::watch_takeover_toast(s.toggle_watch_control(self.ai_level)),
                    2.0,
                ));
            } else {
                s.switch_control();
            }
        }
        if is_key_pressed(KeyCode::V) && !s.paused && !replaying {
            s.r.pov = !s.r.pov;
        }
        s.vfx.banner_top = if crate::hud::crowds_center(&s.m) {
            178.0
        } else if self.c.touch.enabled {
            170.0
        } else if s.m.training {
            214.0
        } else {
            124.0
        };
        if replaying {
            let remaining = replay_total.saturating_sub(s.rec.len());
            let seeking = seek_ran || crate::app::replay_seek::is_seeking();
            if !seeking && !s.paused && remaining > 0 {
                let per_frame = (s.speed() * (dt * 60.0)).ceil().max(1.0) as usize;
                if remaining <= per_frame {
                    for _ in 0..remaining {
                        s.step_visual(&mut self.c, &mut self.audio);
                    }
                } else {
                    s.update(dt, &mut self.c, &mut self.audio);
                }
            }
        } else {
            s.update(dt, &mut self.c, &mut self.audio);
        }
        self.trials_step(dt);
        self.tutorial_step(dt);
        self.journey_watch();
        self.sync_ghost_hud();
        let s = self.session.as_mut().unwrap();
        let scene = !s.paused && s.vfx.scenes.playing();
        if !s.paused && !scene {
            crate::easter::tick(&s.m, &s.stage.info.name, &mut self.audio);
        }
        let framing = if replaying {
            ume_engine::replay_camera::frame(&mut s.m)
        } else {
            None
        };
        crate::power_arena::dock_above_touch_pad(self.c.touch.enabled);
        s.draw(&mut self.g, &self.ui);
        if !s.paused && !scene {
            let gap = if self.c.touch.enabled { 24.0 } else { 8.0 };
            let below_trial = s.m.training && !self.c.touch.enabled;
            let top = if below_trial {
                s.vfx.below_banners(super::trials_hud::TOP) + super::trials_hud::HEIGHT + gap
            } else {
                s.vfx.below_banners(s.vfx.banner_top - gap)
            };
            crate::easter::draw(&self.ui, dt, top, s.hud.comic);
        }
        if let Some(saved) = framing {
            ume_engine::replay_camera::unframe(&mut s.m, saved);
        }
        if replaying {
            crate::app::replay_transport::draw(self);
        }
        if !scene {
            self.trials_draw();
            self.tutorial_draw();
            self.simple_controls_draw();
            self.watch_control_hint_draw();
            if self.survival_is_playing() {
                self.survival_hud();
            }
            if self.story_is_playing() {
                self.story_hud();
            }
            self.time_attack_draw();
            self.nemesis_overlay();
            self.fate_overlay();
        }
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        if let Some(n) = self.session.as_ref().and_then(|s| s.net.as_ref()) {
            self.net_overlay(n);
            if n.desyncs > 0 && !self.desync_reported {
                self.desync_reported = true;
                let (frame, checksum) = n.desync_at.unwrap_or((0, 0));
                let rec = self
                    .session
                    .as_ref()
                    .map(|s| s.rec.clone())
                    .unwrap_or_default();
                match crate::replays::save_desync(
                    &crate::replays::dir(),
                    Some(&n.config),
                    frame,
                    checksum,
                    rec.len(),
                    &rec,
                ) {
                    Ok(p) => {
                        self.msg = format!(
                            "Desync: report at {}",
                            p.file_name()
                                .map(|f| f.to_string_lossy().into_owned())
                                .unwrap_or_default()
                        )
                    }
                    Err(e) => self.msg = e,
                }
            }
        }
        let s = self.session.as_mut().unwrap();
        if s.paused {
            if !replaying {
                self.pause_menu(accept_nav).await;
            }
            self.photo_hint();
            return;
        }
        if !self.first_fight_hint(dt) {
            self.fight_prompts(dt);
        }
        let s = self.session.as_mut().unwrap();
        if let Some((w, t)) = s.over.map(|w| (w, s.over_timer)) {
            if !self.story_wave_next(w) && t > 1.0 && !self.team_next(w) {
                // keep the fight so it can be replayed (not for replays themselves or sequence team bouts)
                if self.replaying.is_none() && !self.team.as_ref().is_some_and(|t| !t.whole_squad())
                {
                    if let Some(s) = self.session.as_ref() {
                        self.last_fight = Some(Replay {
                            sel: self.sel,
                            mode: self.mode,
                            team: self.team.clone(),
                            rec: s.rec.clone(),
                            rules: self.fight_rules,
                            seed: s.seed,
                            life: self.run_life(),
                            pal: self.pal,
                            team_pal: self.team_pal.clone(),
                            net: s.netplay_config(),
                        });
                    }
                    self.archive_last_fight();
                }
                self.record_player_bout(w);
                self.screen = Screen::Results { winner: w, cur: 0 };
                self.audio.sfx("results");
            }
        }
    }

    /// Sequence mode: after a bout the winner keeps (most of) its life and the loser's next teammate steps in.
    /// Returns true when another bout was queued (false → the team match is over / not a sequence).
    pub(super) fn team_next(&mut self, w: usize) -> bool {
        let Some(t) = self.team.as_mut() else {
            return false;
        };
        if t.whole_squad() {
            return false;
        }
        let Some(s) = self.session.as_ref() else {
            return false;
        };
        let ratio =
            s.m.roots()
                .find(|f| f.side == w)
                .map(|f| (f.life / f.life_max).clamp(0.0, 1.0))
                .unwrap_or(1.0);
        // shared team meter carries over to the next fighter
        for side in 0..2 {
            if let Some(f) = s.m.roots().find(|f| f.side == side) {
                t.power[side] = f.power;
            }
        }
        let lose = 1 - w;
        if let Some(k) = t.ko[lose].get_mut(t.idx[lose]) {
            *k = true;
        }
        t.idx[lose] += 1;
        t.life[lose] = 1.0;
        t.life[w] = (ratio + 0.12).min(1.0);
        if t.idx[lose] >= t.members[lose].len() {
            return false;
        }
        self.sel = (t.members[0][t.idx[0]], t.members[1][t.idx[1]], self.sel.2);
        self.audio.stop_music();
        self.session = None;
        self.screen = Screen::Vs { t: 0.0, step: 0 };
        true
    }

    pub(super) fn reset_team(&mut self) {
        if let Some(t) = self.team.as_mut() {
            *t = Team {
                tag: t.tag,
                ..Team::new(t.members[0].clone(), t.members[1].clone(), t.simul)
            };
            self.sel = (t.members[0][0], t.members[1][0], self.sel.2);
        }
    }
}
