use super::*;

pub(super) fn draw(app: &mut App, sheet: Sheet) {
    let ui = &app.ui;
    ui.adapted_modal(PANEL.0, PANEL.1, PANEL.2, PANEL.3, VW, VH);
    let (cx, cy, cw, ch) = CLOSE;
    let hover = app.hover_rect(cx, cy, cw, ch);
    ui.adapted_plate(
        cx,
        cy,
        cw,
        ch,
        Some(if hover {
            hex("#ffd94d")
        } else {
            hex("#ffcc33")
        }),
    );
    ui.text(
        "X",
        cx + cw / 2.0,
        cy + 21.0,
        16.0,
        Color::new(0.07, 0.03, 0.12, 1.0),
        Align::Center,
        true,
    );
    ui.text(
        tr3("REGRAS DA LUTA", "MATCH RULES", "REGLAS DEL COMBATE"),
        VW / 2.0,
        112.0,
        30.0,
        hex("#ffcc33"),
        Align::Center,
        true,
    );
    ui.text(
        tr3(
            "Valem a partir da próxima luta",
            "Apply from the next fight",
            "Valen desde el próximo combate",
        ),
        VW / 2.0,
        138.0,
        15.0,
        hex("#a49cc0"),
        Align::Center,
        false,
    );
    for index in 0..ROWS {
        let (x, y, w, h) = row_rect(index);
        let focused = index == sheet.row;
        ui.adapted_row(x, y, w, h, true);
        if focused {
            ui.adapted_highlight(("rules.row.x", "rules.row.y"), x, y, w, h);
        }
        ui.text(
            row_label(index),
            x + 22.0,
            y + 34.0,
            21.0,
            if focused { WHITE } else { hex("#d8d0f0") },
            Align::Left,
            true,
        );
        let value = format!("‹ {} ›", row_value(&app.settings, index));
        ui.text(
            &value,
            x + w - 22.0,
            y + 34.0,
            21.0,
            if focused { WHITE } else { hex("#22e8ff") },
            Align::Right,
            true,
        );
    }
    let hint = if app.c.touch.enabled {
        tr3(
            "Toque num valor para alterar · X fecha",
            "Tap a value to change · X closes",
            "Toca un valor para cambiar · X cierra",
        )
    } else {
        tr3(
            "Cima/Baixo: navegar · Esq/Dir: alterar · Enter/Esc: fechar",
            "Up/Down: navigate · Left/Right: change · Enter/Esc: close",
            "Arriba/Abajo: navegar · Izq/Der: cambiar · Enter/Esc: cerrar",
        )
    };
    ui.text(
        hint,
        VW / 2.0,
        554.0,
        16.0,
        hex("#a49cc0"),
        Align::Center,
        false,
    );
    if overridden() {
        ui.text(
            tr3(
                "tweaks.toml está sobrescrevendo estas regras (*)",
                "tweaks.toml is overriding these rules (*)",
                "tweaks.toml está sobrescribiendo estas reglas (*)",
            ),
            VW / 2.0,
            588.0,
            15.0,
            hex("#ffcc33"),
            Align::Center,
            true,
        );
    }
}
