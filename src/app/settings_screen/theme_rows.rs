use super::*;
use crate::tweaks::theme_edit::{self, ThemeAct};

fn preset_label(name: &str) -> &'static str {
    match name {
        "emerald" => tr3("Esmeralda", "Emerald", "Esmeralda"),
        "sunset" => tr3("Pôr do sol", "Sunset", "Atardecer"),
        "mono" => tr3("Mono", "Mono", "Mono"),
        _ => tr3("Padrão", "Default", "Estándar"),
    }
}

fn color_row(act: ThemeAct, color: [u8; 3], label: &'static str, hint: &'static str) -> Row {
    row(Act::Theme(act), label, theme_edit::hex(color), hint)
}

pub(super) fn rows() -> Vec<Row> {
    let t = crate::tweaks::current();
    let preset = theme_edit::current_preset();
    vec![
        row(
            Act::Theme(ThemeAct::Preset),
            tr3("Paleta do tema", "Theme preset", "Paleta del tema"),
            preset_label(&preset),
            tr3(
                "Percorre Padrão, Esmeralda, Pôr do sol e Mono sem reiniciar",
                "Cycles Default, Emerald, Sunset and Mono without restarting",
                "Recorre Predeterminado, Esmeralda, Atardecer y Mono sin reiniciar",
            ),
        ),
        color_row(
            ThemeAct::Accent,
            t.accent,
            tr3("Cor de destaque", "Accent colour", "Color de acento"),
            tr3(
                "Seleção, botões, sliders e brilhos do menu",
                "Selection, buttons, sliders and menu glows",
                "Selección, botones, deslizadores y brillos del menú",
            ),
        ),
        color_row(
            ThemeAct::Title,
            t.title,
            tr3("Cor dos títulos", "Title colour", "Color de títulos"),
            tr3(
                "Cabeçalhos e valores destacados dos menus",
                "Menu headings and highlighted values",
                "Títulos y valores destacados de los menús",
            ),
        ),
        color_row(
            ThemeAct::Info,
            t.info,
            tr3("Cor de informações", "Info colour", "Color de información"),
            tr3(
                "Dicas, links e textos de apoio",
                "Hints, links and supporting text",
                "Consejos, enlaces y textos de apoyo",
            ),
        ),
        color_row(
            ThemeAct::Muted,
            t.muted,
            tr3("Cor secundária", "Muted colour", "Color secundario"),
            tr3(
                "Rótulos discretos e textos de menor ênfase",
                "Quiet labels and low-emphasis text",
                "Etiquetas discretas y textos con menos énfasis",
            ),
        ),
        color_row(
            ThemeAct::Text,
            t.text,
            tr3("Cor do texto", "Text colour", "Color del texto"),
            tr3(
                "Texto principal de menus e HUD",
                "Main text of menus and HUD",
                "Texto principal de menús y HUD",
            ),
        ),
        color_row(
            ThemeAct::Life,
            t.life,
            tr3(
                "Cor da barra de vida",
                "Life bar colour",
                "Color de la barra de vida",
            ),
            tr3(
                "Preenchimento da vida na luta",
                "Life fill during fights",
                "Relleno de vida durante el combate",
            ),
        ),
        row(
            Act::Theme(ThemeAct::Reset),
            tr3("Restaurar tema", "Reset theme", "Restaurar tema"),
            tr3("Aplicar", "Apply", "Aplicar"),
            tr3(
                "Volta as cores de menus e HUD ao padrão",
                "Restores menu and HUD colours to default",
                "Restaura los colores de menús y HUD al valor predeterminado",
            ),
        ),
    ]
}
