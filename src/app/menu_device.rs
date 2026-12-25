use crate::controls::Glyphs;
use crate::gamepad::PadKind;
use crate::gfx::*;
use crate::ui::{alpha, hex, Align, Ui, VH};
use crate::ui_tokens::{LIST_W, LIST_X, TEXT_SM};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum ActiveDevice {
    Keyboard,
    Touch,
    Pad(PadKind),
}

impl ActiveDevice {
    pub(super) fn from_glyphs(glyphs: Glyphs) -> Self {
        match glyphs {
            Glyphs::Keyboard => ActiveDevice::Keyboard,
            Glyphs::Touch => ActiveDevice::Touch,
            Glyphs::Pad(kind) => ActiveDevice::Pad(kind),
        }
    }

    pub(super) fn label(self) -> &'static str {
        match self {
            ActiveDevice::Keyboard => crate::i18n::t("controls.keyboard"),
            ActiveDevice::Touch => crate::i18n::t("controls.touch"),
            ActiveDevice::Pad(PadKind::Xbox) => {
                crate::i18n::tr3("Controle Xbox", "Xbox controller", "Mando Xbox")
            }
            ActiveDevice::Pad(PadKind::PlayStation) => crate::i18n::tr3(
                "Controle PlayStation",
                "PlayStation controller",
                "Mando PlayStation",
            ),
            ActiveDevice::Pad(PadKind::Generic) => {
                crate::i18n::tr3("Controle", "Controller", "Mando")
            }
        }
    }

    fn color(self) -> Color {
        match self {
            ActiveDevice::Keyboard => hex("#22e8ff"),
            ActiveDevice::Touch => hex("#ffcc33"),
            ActiveDevice::Pad(_) => hex("#7dffb0"),
        }
    }
}

pub(super) fn summary(device: ActiveDevice, pads: usize) -> String {
    let base = device.label();
    let extra = match device {
        ActiveDevice::Pad(_) if pads > 1 => Some(format!("+{}", pads - 1)),
        ActiveDevice::Pad(_) => None,
        _ if pads == 1 => Some(
            crate::i18n::tr3(
                "1 controle conectado",
                "1 controller connected",
                "1 mando conectado",
            )
            .to_string(),
        ),
        _ if pads > 1 => Some(format!(
            "{pads} {}",
            crate::i18n::tr3(
                "controles conectados",
                "controllers connected",
                "mandos conectados"
            )
        )),
        _ => None,
    };
    match extra {
        Some(extra) => format!("{base} · {extra}"),
        None => base.to_string(),
    }
}

pub(super) fn draw_footer(ui: &Ui, glyphs: Glyphs, pads: usize) {
    let device = ActiveDevice::from_glyphs(glyphs);
    let label = summary(device, pads);
    let dot = 4.5;
    let pad_x = 11.0;
    let text_w = ui.measure(&label, TEXT_SM, false);
    let w = pad_x + dot * 2.0 + 8.0 + text_w + pad_x;
    let x = LIST_X + LIST_W - w;
    let y = VH - 36.0;
    let dot_color = device.color();
    ui.rect(x, y, w, 24.0, Color::new(0.06, 0.05, 0.12, 0.82));
    ui.rect_lines(x, y, w, 24.0, 1.0, alpha(dot_color, 0.5));
    draw_circle(ui.x(x + pad_x + dot), ui.y(y + 12.0), dot * ui.s, dot_color);
    ui.text(
        &label,
        x + pad_x + dot * 2.0 + 8.0,
        y + 16.0,
        TEXT_SM,
        hex("#e6dffa"),
        Align::Left,
        false,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{set, Lang};

    #[test]
    fn glyphs_map_to_the_active_device() {
        set(Lang::En);
        assert_eq!(
            ActiveDevice::from_glyphs(Glyphs::Keyboard),
            ActiveDevice::Keyboard
        );
        assert_eq!(
            ActiveDevice::from_glyphs(Glyphs::Touch),
            ActiveDevice::Touch
        );
        assert_eq!(
            ActiveDevice::from_glyphs(Glyphs::Pad(PadKind::Xbox)),
            ActiveDevice::Pad(PadKind::Xbox)
        );
        assert_eq!(
            ActiveDevice::from_glyphs(Glyphs::Pad(PadKind::PlayStation)),
            ActiveDevice::Pad(PadKind::PlayStation)
        );
    }

    #[test]
    fn summary_names_the_active_device_and_connected_pads() {
        set(Lang::En);
        assert_eq!(summary(ActiveDevice::Keyboard, 0), "Keyboard");
        assert_eq!(
            summary(ActiveDevice::Keyboard, 1),
            "Keyboard · 1 controller connected"
        );
        assert_eq!(
            summary(ActiveDevice::Keyboard, 2),
            "Keyboard · 2 controllers connected"
        );
        assert_eq!(summary(ActiveDevice::Touch, 0), "Touch");
        assert_eq!(
            summary(ActiveDevice::Pad(PadKind::Xbox), 1),
            "Xbox controller"
        );
        assert_eq!(
            summary(ActiveDevice::Pad(PadKind::Xbox), 3),
            "Xbox controller · +2"
        );
        assert_eq!(
            summary(ActiveDevice::Pad(PadKind::PlayStation), 1),
            "PlayStation controller"
        );
        assert_eq!(
            summary(ActiveDevice::Pad(PadKind::Generic), 1),
            "Controller"
        );
    }

    #[test]
    fn labels_follow_the_current_language() {
        set(Lang::Pt);
        assert_eq!(summary(ActiveDevice::Keyboard, 0), "Teclado");
        assert_eq!(summary(ActiveDevice::Touch, 0), "Toque");
        assert_eq!(
            summary(ActiveDevice::Pad(PadKind::PlayStation), 2),
            "Controle PlayStation · +1"
        );
        set(Lang::Es);
        assert_eq!(
            summary(ActiveDevice::Keyboard, 1),
            "Teclado · 1 mando conectado"
        );
        assert_eq!(summary(ActiveDevice::Pad(PadKind::Xbox), 1), "Mando Xbox");
        set(Lang::En);
    }
}
