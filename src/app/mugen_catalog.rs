use crate::app::App;
use crate::controls::nav;
use crate::gfx::*;
use crate::i18n::{fill, tr3};
use crate::registry::{reason_counts, Quarantined};
use crate::ui::*;

mod tabs;

pub(super) const LIST_ROWS: usize = 10;
pub(super) const LIST_H: f32 = 44.0;
pub(super) const TOP: f32 = 218.0;
const GALLERY: u8 = 0;
const QUARANTINE: u8 = 1;
const BUTTON: (f32, f32, f32, f32) = (40.0, 82.0, 330.0, 50.0);

pub(super) fn short(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        format!("{}…", s.chars().take(max).collect::<String>())
    }
}

impl App {
    pub(super) fn mugen_screen_step(&mut self) {
        let super::Screen::Mugen { view, page } = self.screen else {
            return;
        };
        let next = match self.mugen_catalog(view, page) {
            Some((view, page)) => super::Screen::Mugen { view, page },
            None => super::Screen::Menu {
                cur: super::menu_return::slot(),
            },
        };
        self.screen = next;
        if let Some(i) = super::mugen_roster::take_train() {
            self.start_training_with(i);
        }
    }

    pub(crate) fn mugen_catalog(&mut self, view: u8, page: usize) -> Option<(u8, usize)> {
        crate::screen_art::ScreenArt::Archive.background(&self.ui);
        self.reg.reap_streams();
        if view == GALLERY && super::mugen_roster::sheet_open() {
            let list = self.roster_list();
            let keep = list.get(super::mugen_roster::state().cur).copied();
            self.reg.trim_cache(keep.as_slice());
            self.mugen_sheet(&list);
            return super::mugen_roster::leave_direct_sheet().then_some((view, page));
        }
        self.reg.trim_cache(&[]);
        let loaded = self.reg.chars.iter().filter(|c| c.mugen).count();
        let stages = self.reg.stages.iter().filter(|s| s.mugen).count();
        self.catalog_header(loaded, &self.reg.quarantined, stages);
        self.import_button_row();

        let (mut view, mut page) = (view, page);
        let filter_busy = view == GALLERY && self.roster_filter_keys();
        if !filter_busy && is_key_pressed(KeyCode::Tab) {
            view = if view == GALLERY { QUARANTINE } else { GALLERY };
            page = 0;
        }
        let (page, pages, total) = if view == GALLERY {
            self.roster_filter_box();
            let list = self.roster_list();
            let page = self.mugen_roster(&list);
            (
                page,
                super::mugen_roster_nav::page_count(list.len()),
                list.len(),
            )
        } else {
            let q_len = self.reg.quarantined.len();
            let pages = q_len.div_ceil(LIST_ROWS).max(1);
            if self.c.pressed(nav::RIGHT) && page + 1 < pages {
                page += 1;
            }
            if self.c.pressed(nav::LEFT) && page > 0 {
                page -= 1;
            }
            let page = page.min(pages - 1);
            let quarantined = self.reg.quarantined.clone();
            self.catalog_list(&quarantined, page);
            (page, pages, q_len)
        };
        let picked = self.catalog_tabs(view, total);
        self.catalog_footer(page, pages);

        if !filter_busy && self.c.pressed(nav::BACK) {
            return None;
        }
        Some((picked, if picked == view { page } else { 0 }))
    }

    fn import_button_row(&mut self) {
        let (x, y, w, h) = BUTTON;
        let hover = self.hover_rect(x, y, w, h) || super::mugen_roster::button_focused();
        let label = tr3("IMPORTAR .ZIP", "IMPORT .ZIP", "IMPORTAR .ZIP");
        let glow = if hover {
            1.0
        } else {
            0.35 + 0.2 * (self.ui.t * 3.0).sin().abs()
        };
        self.slanted_button((x, y, w, h), label, hex("#22e8ff"), glow);
        let hint = if cfg!(target_arch = "wasm32") {
            tr3("Escolha um ou mais .zip de personagens e cenários M.U.G.E.N · ou arraste-os para esta janela", "Pick one or more .zip files of M.U.G.E.N characters and stages · or drag them onto this window", "Elige uno o más .zip de personajes y escenarios M.U.G.E.N · o arrástralos a esta ventana")
        } else {
            tr3(
                "Enter ou clique para escolher .zip · ou coloque pastas em chars/ e stages/",
                "Press Enter or click to pick .zip files · or place folders in chars/ and stages/",
                "Pulsa Enter o haz clic para elegir .zip · o coloca carpetas en chars/ y stages/",
            )
        };
        let size = self.fit_size(hint, 16.0, 12.0, VW - x - w - 60.0);
        self.ui.text(
            hint,
            x + w + 28.0,
            y + h / 2.0 + 6.0,
            size,
            hex("#e6e0f5"),
            Align::Left,
            false,
        );
        let ui = &self.ui;
        crate::import_button::place(ui.x(x), ui.y(y), w * ui.s, h * ui.s);
        #[cfg(not(target_arch = "wasm32"))]
        {
            if (self.c.pressed(nav::OK) && super::mugen_roster::button_focused())
                || self.clicked_rect(x, y, w, h)
            {
                self.audio.sfx("confirm");
                crate::native_import::pick();
            }
            if let Some(text) = crate::native_import::take_notice() {
                self.msg = text;
            }
        }
    }

    fn catalog_header(&self, loaded: usize, quarantined: &[Quarantined], stages: usize) {
        self.ui.gradient_v(
            0.0,
            0.0,
            VW,
            220.0,
            Color::new(0.02, 0.01, 0.06, 0.85),
            Color::new(0.02, 0.01, 0.06, 0.0),
        );
        self.ui.adapted_title(
            40.0,
            56.0,
            tr3(
                "IMPORTAR M.U.G.E.N",
                "IMPORT M.U.G.E.N",
                "IMPORTAR M.U.G.E.N",
            ),
        );
        let summary = fill(
            tr3(
                "Carregados: {n} personagens   ·   Em quarentena: {q}   ·   Cenários: {s}",
                "Loaded: {n} characters   ·   Quarantined: {q}   ·   Stages: {s}",
                "Cargados: {n} personajes   ·   En cuarentena: {q}   ·   Escenarios: {s}",
            ),
            &[
                ("n", &loaded.to_string()),
                ("q", &quarantined.len().to_string()),
                ("s", &stages.to_string()),
            ],
        );
        self.ui
            .text(&summary, 40.0, 164.0, 22.0, WHITE, Align::Left, false);
        if quarantined.is_empty() {
            self.ui.text(
                tr3(
                    "Nenhum personagem quebrado: todos os arquivos referenciados existem.",
                    "No broken characters: every referenced file exists.",
                    "Ningún personaje roto: todos los archivos referenciados existen.",
                ),
                40.0,
                190.0,
                16.0,
                hex("#9fe8a8"),
                Align::Left,
                false,
            );
        }
        for (k, (label, n)) in reason_counts(quarantined).iter().take(2).enumerate() {
            let text = format!("· {}: {n}", super::mugen_gallery::reason_text(label));
            self.ui.text(
                &text,
                40.0,
                188.0 + k as f32 * 20.0,
                16.0,
                hex("#ff9b9b"),
                Align::Left,
                false,
            );
        }
        let warned = crate::registry::warnings::snapshot();
        if !warned.is_empty() {
            let text = fill(
                tr3(
                    "· Avisos de recursos opcionais ausentes: {n} personagens",
                    "· Optional file warnings: {n} characters",
                    "· Avisos de archivos opcionales: {n} personajes",
                ),
                &[("n", &warned.len().to_string())],
            );
            self.ui
                .text(&text, 40.0, 228.0, 16.0, hex("#ffcc33"), Align::Left, false);
        }
    }

    fn catalog_footer(&self, page: usize, pages: usize) {
        let nav_hint = fill(
            tr3("Página {p}/{n}   ·   SETAS navegam   ·   [/] buscar   ·   ENTER ficha   ·   F filtro   ·   TAB quarentena   ·   ESC voltar", "Page {p}/{n}   ·   ARROWS move   ·   [/] search   ·   ENTER sheet   ·   F filter   ·   TAB quarantine   ·   ESC back", "Página {p}/{n}   ·   FLECHAS mueven   ·   [/] buscar   ·   ENTER ficha   ·   F filtro   ·   TAB cuarentena   ·   ESC volver"),
            &[("p", &(page + 1).to_string()), ("n", &pages.to_string())],
        );
        self.ui.text(
            &nav_hint,
            156.0,
            686.0,
            15.0,
            hex("#c9c2e2"),
            Align::Left,
            false,
        );
    }
}
