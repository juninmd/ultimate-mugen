use crate::gfx::Color;
use crate::i18n::tr3;
use crate::ui::{hex, Align, Ui};
use ume_engine::training_frame::{frame_data_label, FrameData};

const CARD: (f32, f32, f32, f32) = (24.0, 540.0, 360.0, 80.0);

pub fn draw(ui: &Ui, overlay: bool, last: Option<FrameData>) {
    if !overlay {
        return;
    }
    let (x, y, w, h) = CARD;
    ui.hud_card((x, y, w, h), hex("#4aa3ff"), 0.94);
    ui.text(
        &tr3("OVERLAY DE DADOS DE QUADRO (F1)", "FRAME DATA OVERLAY (F1)", "OVERLAY DE DATOS DE CUADRO (F1)"),
        x + 12.0,
        y + 20.0,
        15.0,
        Color::new(1.0, 1.0, 1.0, 0.9),
        Align::Left,
        true,
    );
    let body = match last {
        Some(fd) => frame_data_label(fd),
        None => tr3("execute um golpe", "throw a move", "usa un golpe").to_string(),
    };
    ui.text(&body, x + 12.0, y + 50.0, 20.0, hex("#ffcc33"), Align::Left, true);
    ui.text(
        &tr3("S inicial · A ativo · R recuperação · B bloqueio · H acerto", "S startup · A active · R recovery · B block · H hit", "S inicio · A activo · R recuperación · B bloqueo · H golpe"),
        x + 12.0,
        y + 68.0,
        11.0,
        Color::new(1.0, 1.0, 1.0, 0.65),
        Align::Left,
        false,
    );
}

#[cfg(test)]
mod tests {
    use super::CARD;
    use ume_engine::training_frame::{frame_data_label, FrameData};

    #[test]
    fn card_fits_inside_the_virtual_screen() {
        let (x, y, w, h) = CARD;
        assert!(x >= 0.0 && y >= 0.0 && x + w <= crate::ui::VW && y + h <= crate::ui::VH);
    }

    #[test]
    fn overlay_label_uses_engine_frame_data() {
        let fd = FrameData { startup: 4, active: 2, recovery: 8, block_advantage: -2, hit_advantage: 3 };
        assert_eq!(frame_data_label(fd), "S:4 A:2 R:8 B:-2 H:3");
    }
}
