use crate::app::App;
use crate::audio::Audio;
use crate::controls::Controls;
use crate::i18n::tr3;
use crate::session::Session;
use crate::gfx::{is_key_pressed, KeyCode};

pub(crate) const TOAST_SECONDS: f32 = 2.0;

pub(crate) fn can_step(training: bool, paused: bool, replaying: bool, confirm_open: bool) -> bool {
    training && paused && !replaying && !confirm_open
}

pub(crate) fn frame_label(frame: i64) -> String {
    format!("{} {frame}", tr3("Quadro", "Frame", "Cuadro"))
}

pub(crate) fn step(s: &mut Session, c: &mut Controls, audio: &mut Audio) -> String {
    s.step_frame(c, audio);
    frame_label(s.m.game_time)
}

impl App {
    pub(crate) fn training_step_frame(&mut self) {
        let App { session, c, audio, pause, .. } = self;
        let Some(s) = session.as_mut() else { return };
        let label = step(s, c, audio);
        pause.toast = Some((label, TOAST_SECONDS));
    }

    pub(crate) fn training_frame_overlay_hotkey(&mut self) {
        let training = self.session.as_ref().is_some_and(|s| s.m.training);
        if !training || self.replaying.is_some() || !is_key_pressed(KeyCode::F1) {
            return;
        }
        let Some(s) = self.session.as_mut() else { return };
        let on = s.training_frame.toggle();
        let state = if on {
            tr3("ligado", "on", "activado")
        } else {
            tr3("desligado", "off", "desactivado")
        };
        let label = format!("{} · {state}", tr3("Overlay de dados de quadro (F1)", "Frame data overlay (F1)", "Overlay de datos de cuadro (F1)"));
        self.audio.sfx("select");
        self.pause.toast = Some((label, TOAST_SECONDS));
    }

    pub(crate) fn training_snapshot_hotkeys(&mut self) {
        let training = self.session.as_ref().is_some_and(|s| s.m.training);
        if !training || self.replaying.is_some() {
            return;
        }
        if is_key_pressed(KeyCode::F5) {
            self.training_save_state();
        }
        if is_key_pressed(KeyCode::F9) {
            self.training_load_state();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_paused_training_without_a_dialog_can_step() {
        assert!(can_step(true, true, false, false));
        assert!(!can_step(false, true, false, false));
        assert!(!can_step(true, false, false, false));
        assert!(!can_step(true, true, true, false));
        assert!(!can_step(true, true, false, true));
    }

    #[test]
    fn frame_label_keeps_the_tick_number() {
        for frame in [0, 1, 12345] {
            let label = frame_label(frame);
            assert!(label.ends_with(&frame.to_string()), "{label}");
        }
    }
}
