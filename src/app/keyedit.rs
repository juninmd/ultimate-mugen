//! Keyboard rebinding screen (reached from CONTROLES): one column per player, pick an action and press the new key.
use super::keyedit_note::conflict_note;
use super::*;
use crate::keybinds::{self, ACTIONS};

const ROWS_HEIGHT: f32 = 532.0;

pub struct KeyEdit {
    pub slot: usize,
    pub cur: usize,
    pub waiting: bool,
    pub reset_armed: bool,
    pub msg: String,
}

impl App {
    pub(super) fn key_editor(&mut self) {
        let Some(mut ed) = self.key_edit.take() else {
            return;
        };
        crate::screen_art::ScreenArt::Workshop.background(&self.ui);
        self.ui.adapted_title(
            40.0,
            56.0,
            crate::i18n::tr3(
                "TECLADO · PERSONALIZAR",
                "KEYBOARD · CUSTOMIZE",
                "TECLADO · PERSONALIZAR",
            ),
        );
        let n = ACTIONS.len();
        let row = ROWS_HEIGHT / n as f32;
        let mut close = false;
        if ed.waiting {
            if is_key_pressed(KeyCode::Escape) {
                ed.waiting = false;
                ed.msg = crate::i18n::tr3("Cancelado.", "Cancelled.", "Cancelado.").into();
            } else if let Some(kc) = get_last_key_pressed() {
                if keybinds::id(kc).is_some() {
                    let conflicts = self.c.keys.conflicts(ed.slot, ed.cur, kc);
                    self.c.keys.assign(ed.slot, ed.cur, kc);
                    self.c.keys.save();
                    ed.msg = format!(
                        "{}: {}{}",
                        keybinds::action_label(ed.cur),
                        keybinds::label(kc),
                        conflict_note(conflicts)
                    );
                    ed.waiting = false;
                } else {
                    ed.msg = crate::i18n::tr3(
                        "Essa tecla não pode ser usada. Tente outra (Esc cancela).",
                        "That key cannot be used. Try another (Esc cancels).",
                        "Esa tecla no se puede usar. Prueba otra (Esc cancela).",
                    )
                    .into();
                }
            }
        } else {
            if ed.reset_armed && get_last_key_pressed().is_some_and(|k| k != KeyCode::Delete) {
                ed.reset_armed = false;
                ed.msg.clear();
            }
            if self.c.pressed(nav::DOWN) {
                ed.cur = (ed.cur + 1) % n;
            }
            if self.c.pressed(nav::UP) {
                ed.cur = (ed.cur + n - 1) % n;
            }
            if self.c.pressed(nav::LEFT) || self.c.pressed(nav::RIGHT) {
                ed.slot = 1 - ed.slot;
            }
            if self.c.pressed(nav::OK) {
                ed.waiting = true;
                ed.msg.clear();
                while get_last_key_pressed().is_some() {}
            }
            if is_key_pressed(KeyCode::Delete) {
                ed.msg = super::keyedit_note::reset_press(
                    &mut self.c.keys,
                    ed.slot,
                    &mut ed.reset_armed,
                );
            }
            if self.c.pressed(nav::BACK) {
                close = true;
            }
        }
        for slot in 0..2 {
            let x = 40.0 + slot as f32 * 620.0;
            let accent = hex(if slot == 0 { "#22e8ff" } else { "#ff4d6d" });
            self.ui.adapted_glass(
                x - 16.0,
                86.0,
                596.0,
                584.0,
                accent,
                if ed.slot == slot { 1.0 } else { 0.7 },
            );
            self.ui.text(
                &format!(
                    "{} {}",
                    crate::i18n::tr3("Jogador", "Player", "Jugador"),
                    slot + 1
                ),
                x,
                112.0,
                24.0,
                hex(if slot == 0 { "#22e8ff" } else { "#ff4d6d" }),
                Align::Left,
                true,
            );
            for i in 0..n {
                let y = 130.0 + i as f32 * row;
                let sel = ed.slot == slot && ed.cur == i;
                if !ed.waiting && self.clicked_rect(x, y + 2.0, 560.0, row) {
                    ed.slot = slot;
                    ed.cur = i;
                    ed.waiting = true;
                    ed.msg.clear();
                    while get_last_key_pressed().is_some() {}
                }
                if sel {
                    self.ui.adapted_row(x - 6.0, y + 2.0, 572.0, row, true);
                    self.ui.rect(
                        x - 6.0,
                        y + 2.0,
                        4.0,
                        row,
                        if ed.waiting { hex("#ffcc33") } else { accent },
                    );
                }
                let kc = self.c.keys.slots[slot][i];
                let shown = if sel && ed.waiting {
                    crate::i18n::tr3("pressione uma tecla…", "press a key…", "pulsa una tecla…")
                } else {
                    keybinds::label(kc)
                };
                self.ui.text(
                    keybinds::action_label(i),
                    x,
                    y + 22.0,
                    19.0,
                    WHITE,
                    Align::Left,
                    false,
                );
                self.ui.text(
                    shown,
                    x + 540.0,
                    y + 22.0,
                    19.0,
                    if sel && ed.waiting {
                        hex("#ffcc33")
                    } else {
                        hex("#22e8ff")
                    },
                    Align::Right,
                    true,
                );
            }
        }
        if !ed.msg.is_empty() {
            self.ui.text(
                &ed.msg,
                560.0,
                54.0,
                20.0,
                hex(if ed.reset_armed { "#ffcc33" } else { "#6dff9e" }),
                Align::Left,
                false,
            );
        }
        let hint = crate::i18n::tr3("Cima/Baixo: ação · Esq/Dir: jogador · Enter ou clique: trocar tecla · Del: restaurar padrão do jogador · Esc: voltar", "Up/Down: action · Left/Right: player · Enter or click: rebind key · Del: reset player defaults · Esc: back", "Arriba/Abajo: acción · Izq/Der: jugador · Enter o clic: cambiar tecla · Supr: restaurar jugador · Esc: volver");
        let size = self.fit_size(hint, 18.0, 13.0, VW - 186.0);
        self.ui
            .text(hint, 156.0, 700.0, size, hex("#a49cc0"), Align::Left, false);
        if !close {
            self.key_edit = Some(ed);
        }
    }
}
