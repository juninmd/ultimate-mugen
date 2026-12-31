pub(crate) const PRESETS: [(f32, &str); 4] =
    [(1.0, "100%"), (0.75, "75%"), (0.5, "50%"), (0.25, "25%")];

pub(crate) fn next(index: usize) -> usize {
    (index + 1) % PRESETS.len()
}

pub(crate) fn speed(index: usize) -> f32 {
    PRESETS.get(index).unwrap_or(&PRESETS[0]).0
}

pub(crate) fn label(index: usize) -> &'static str {
    PRESETS.get(index).unwrap_or(&PRESETS[0]).1
}

pub(crate) fn toast(index: usize) -> String {
    format!(
        "{} {label}",
        crate::i18n::tr3(
            "Velocidade do treino",
            "Training speed",
            "Velocidad de entrenamiento"
        ),
        label = label(index)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_cycle_and_wrap() {
        assert_eq!(next(0), 1);
        assert_eq!(next(3), 0);
    }

    #[test]
    fn unknown_index_falls_back_to_full_speed() {
        assert_eq!(speed(99), 1.0);
        assert_eq!(label(99), "100%");
    }

    #[test]
    fn presets_cover_slow_motion_and_normal() {
        assert_eq!(PRESETS.first().map(|p| p.0), Some(1.0));
        assert!(PRESETS.iter().any(|(s, _)| *s == 0.25));
        for (s, l) in PRESETS {
            assert!(s > 0.0 && s <= 1.0, "{l}");
            assert!(l.ends_with('%'));
        }
    }

    #[test]
    fn toast_names_the_selected_speed() {
        let text = toast(2);
        assert!(text.contains("50%"), "{text}");
    }
}

impl super::super::App {
    pub(crate) fn training_speed_hotkey(&mut self) {
        let (training, debug) = self
            .session
            .as_ref()
            .map_or((false, false), |s| (s.m.training, s.r.debug));
        if !training || debug || self.replaying.is_some() {
            return;
        }
        if crate::gfx::is_key_pressed(crate::gfx::KeyCode::F6) {
            self.cycle_training_speed();
        }
    }

    pub(crate) fn cycle_training_speed(&mut self) {
        self.training_speed = next(self.training_speed);
        self.apply_training_speed();
        self.pause.toast = Some((toast(self.training_speed), 2.0));
    }

    pub(crate) fn apply_training_speed(&mut self) {
        let speed = speed(self.training_speed);
        if let Some(s) = self.session.as_mut() {
            if s.m.training {
                s.set_speed(speed);
            }
        }
    }
}
