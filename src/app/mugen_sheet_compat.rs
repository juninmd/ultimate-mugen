use super::*;
use crate::i18n::tr3;
use ume_engine::chardef::CharDef;
use ume_engine::diagnostics::Category;

const PANEL: (f32, f32, f32, f32) = (900.0, 196.0, 340.0, 124.0);
const SHOWN: usize = 3;

fn category_label(c: Category) -> &'static str {
    match c {
        Category::Controller => tr3("controller", "controller", "controller"),
        Category::Parameter => tr3("parâmetro", "parameter", "parámetro"),
        Category::Trigger | Category::StringTrigger => tr3("trigger", "trigger", "trigger"),
        Category::Redirection => tr3("redirecionamento", "redirection", "redirección"),
        Category::AssertFlag => tr3("flag", "flag", "flag"),
    }
}

fn share_color(share: f32) -> Color {
    if share >= 0.95 {
        hex("#5ee08a")
    } else if share >= 0.8 {
        hex("#ffc857")
    } else {
        hex("#ff6b78")
    }
}

impl App {
    pub(super) fn sheet_compat(&self, i: usize, def: Option<&CharDef>) {
        if !self.reg.chars[i].mugen {
            return;
        }
        let Some(def) = def else { return };
        let diagnostics = def.diagnostics();
        let share = diagnostics.clean_share(def.states.len());
        let (x, y, w, h) = PANEL;
        crate::menu_art::glass(&self.ui, x, y, w, h, 1.0);
        let title = tr3("COMPATIBILIDADE", "COMPATIBILITY", "COMPATIBILIDAD");
        self.ui.text(
            title,
            x + 14.0,
            y + 24.0,
            14.0,
            hex("#8a8fa6"),
            Align::Left,
            true,
        );
        let color = share_color(share);
        let percent = format!("{}%", (share * 100.0).floor() as u32);
        self.ui.text(
            &percent,
            x + w - 14.0,
            y + 30.0,
            30.0,
            color,
            Align::Right,
            true,
        );
        let bar_w = w - 28.0;
        self.ui.rect(
            x + 14.0,
            y + 40.0,
            bar_w,
            6.0,
            Color::new(1.0, 1.0, 1.0, 0.1),
        );
        self.ui.rect(x + 14.0, y + 40.0, bar_w * share, 6.0, color);
        let ranked = diagnostics.ranked();
        if ranked.is_empty() {
            let clean = tr3(
                "Tudo o que este personagem usa é suportado.",
                "Everything this character uses is supported.",
                "Todo lo que usa este personaje está soportado.",
            );
            self.ui
                .text(clean, x + 14.0, y + 70.0, 14.0, WHITE, Align::Left, false);
            return;
        }
        for (row, (category, name, states)) in ranked.iter().take(SHOWN).enumerate() {
            let line = format!(
                "{} · {} ({})",
                category_label(*category),
                super::mugen_catalog::short(name, 22),
                states
            );
            self.ui.text(
                &line,
                x + 14.0,
                y + 66.0 + row as f32 * 17.0,
                13.0,
                Color::new(0.88, 0.86, 0.96, 0.9),
                Align::Left,
                false,
            );
        }
        if ranked.len() > SHOWN {
            let more = format!("+{} {}", ranked.len() - SHOWN, tr3("itens", "more", "más"));
            self.ui.text(
                &more,
                x + w - 14.0,
                y + 66.0 + 2.0 * 17.0,
                13.0,
                hex("#8a8fa6"),
                Align::Right,
                false,
            );
        }
    }
}
