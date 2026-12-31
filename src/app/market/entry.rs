use super::entry_copy::copy_for;
use super::*;
use crate::i18n::tr3;
use crate::market::{typing_supported, SUGGESTED};

const FRAME: (f32, f32, f32, f32) = (190.0, 170.0, 900.0, 380.0);

impl App {
    pub(super) fn market_repo_line(&self, key: &str, count: usize, listed: u64) -> String {
        let items = tr3("itens", "items", "elementos");
        match self.market.access(key) {
            Access::Refused => tr3(
                "sem acesso · T para o token",
                "no access · T for the token",
                "sin acceso · T para el token",
            )
            .into(),
            Access::Token => format!(
                "{count} {items} · {} · {}",
                ago(listed),
                tr3("com token", "with token", "con token")
            ),
            Access::Open => format!("{count} {items} · {}", ago(listed)),
        }
    }

    pub(super) fn market_token_line(&self, x: f32, y: f32, modal: bool, acts: &mut Vec<Act>) {
        let line = if self.market.has_general_token() {
            tr3(
                "Token geral: ativo (H altera)",
                "General token: active (H changes it)",
                "Token general: activo (H lo cambia)",
            )
        } else {
            tr3(
                "60 consultas por hora (H aumenta o limite)",
                "60 requests per hour (H raises the limit)",
                "60 consultas por hora (H aumenta el límite)",
            )
        };
        self.ui.text(
            line,
            x + 16.0,
            y + 482.0,
            13.0,
            hex("#a49cc0"),
            Align::Left,
            false,
        );
        if self.clicked_rect(x + 8.0, y + 470.0, 314.0, 14.0) && !modal {
            acts.push(Act::GeneralToken);
        }
    }

    pub(super) fn market_ask(&mut self, ask: Ask) {
        #[cfg(target_arch = "wasm32")]
        crate::market::ask::show_form(&self.market_form(&ask));
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.market_ui.entry = Some(TextEntry {
                ask,
                buf: String::new(),
                suggestion: 0,
            });
        }
    }

    pub(super) fn market_pending_ask(&mut self) {
        #[cfg(target_arch = "wasm32")]
        for (code, value) in crate::market::web_glue::take_answers() {
            if let Some(ask) = Ask::from_code(&code) {
                self.market_answer(&ask, value.as_deref());
            }
        }
        if self.market_ui.entry.is_none() {
            if let Some(key) = self.market.take_wanted_token() {
                self.market_ask(Ask::RepoToken(key));
            }
        }
    }

    fn market_has_token(&self, ask: &Ask) -> bool {
        match ask {
            Ask::Repo => false,
            Ask::RepoToken(key) => self.market.has_token(key),
            Ask::GeneralToken => self.market.has_general_token(),
        }
    }

    fn market_ask_copy(&self, ask: &Ask) -> super::entry_copy::AskCopy {
        let key = match ask {
            Ask::RepoToken(key) => Some(key.as_str()),
            _ => None,
        };
        copy_for(
            ask,
            key.and_then(|k| self.market.state.repo(k)).map(|r| &r.repo),
        )
    }

    #[cfg(target_arch = "wasm32")]
    fn market_form(&self, ask: &Ask) -> serde_json::Value {
        let copy = self.market_ask_copy(ask);
        serde_json::json!({
            "code": ask.code(),
            "title": copy.title,
            "lines": copy.lines,
            "secret": ask.is_token(),
            "link": copy.link.map(|(label, url)| serde_json::json!({ "label": label, "url": url })),
            "save": if ask.is_token() { tr3("Salvar", "Save", "Guardar") } else { tr3("Adicionar", "Add", "Añadir") },
            "cancel": mt("Cancelar"),
            "remove": self.market_has_token(ask).then(|| tr3("Remover token", "Remove token", "Quitar token")),
            "suggestions": if ask.is_token() { vec![] } else { SUGGESTED.iter().map(|(repo, _)| *repo).collect::<Vec<_>>() },
        })
    }

    fn market_answer(&mut self, ask: &Ask, value: Option<&str>) {
        self.market.notice.clear();
        self.market.notice_error = false;
        match ask {
            Ask::GeneralToken => self.market.set_general_token(value),
            Ask::RepoToken(key) => self.market.set_repo_token(key, value),
            Ask::Repo => match self.market.add_repo(value.unwrap_or_default()) {
                Ok(key) => {
                    if let Some(i) = self.market.state.repos.iter().position(|r| r.key == key) {
                        self.market_ui.repo = i;
                        self.market_ui.view = View::Browse;
                        self.market_ui.cur = 0;
                        self.market_ui.scroll = 0;
                    }
                }
                Err(message) => {
                    self.market.notice = message;
                    self.market.notice_error = true;
                }
            },
        }
    }

    pub(super) fn market_entry_modal(&mut self) {
        let Some(mut e) = self.market_ui.entry.take() else {
            return;
        };
        self.market_type_into(&mut e);
        let (x, y, w, h) = FRAME;
        let copy = self.market_ask_copy(&e.ask);
        let token = e.ask.is_token();
        self.ui.adapted_modal(x, y, w, h, VW, VH);
        self.ui.text(
            &short(&copy.title, 52),
            x + 30.0,
            y + 48.0,
            26.0,
            hex("#ffcc33"),
            Align::Left,
            true,
        );
        for (i, line) in copy.lines.iter().enumerate() {
            self.ui.text(
                line,
                x + 30.0,
                y + 82.0 + i as f32 * 24.0,
                17.0,
                hex("#a49cc0"),
                Align::Left,
                false,
            );
        }
        let field = y + 90.0 + copy.lines.len() as f32 * 24.0;
        self.ui.adapted_field(x + 30.0, field, w - 60.0, 46.0);
        let typed = e.buf.chars().count();
        let shown = match (token, typed) {
            (true, 0) => String::new(),
            (true, n) => format!("{}  ({n})", "•".repeat(n.min(48))),
            _ => short(&e.buf, 70),
        };
        let caret = if (self.ui.t * 2.0) as i32 % 2 == 0 {
            "|"
        } else {
            ""
        };
        self.ui.text(
            &format!("{shown}{caret}"),
            x + 44.0,
            field + 32.0,
            24.0,
            WHITE,
            Align::Left,
            false,
        );
        let mut below = field + 74.0;
        if !typing_supported() {
            let line = if token {
                tr3("Este aparelho não tem teclado em jogo: salve o token na versão web.", "This device has no in-game keyboard: save the token on the web version.", "Este dispositivo no tiene teclado en el juego: guarda el token en la versión web.")
            } else {
                mt("Este aparelho não tem teclado em jogo: escolha uma sugestão abaixo.")
            };
            self.ui.text(
                line,
                x + 30.0,
                below,
                17.0,
                hex("#ff9e6d"),
                Align::Left,
                false,
            );
            below += 26.0;
        }
        if !token {
            self.market_suggestions(&mut e, x, below, w);
        }
        let by = y + h - 64.0;
        if let Some((label, url)) = &copy.link {
            if self.market_button(x + 30.0, by, 250.0, label, "", hex("#5865f2"), true) {
                crate::open_link::open(url);
            }
        }
        if self.market_has_token(&e.ask)
            && self.market_button(
                x + 290.0,
                by,
                150.0,
                tr3("Remover token", "Remove token", "Quitar token"),
                "",
                hex("#ff4d6d"),
                true,
            )
        {
            self.market_answer(&e.ask, None);
            return;
        }
        let paste = crate::clipboard::SUPPORTED
            && self.market_button(
                x + w - 440.0,
                by,
                130.0,
                tr3("Colar", "Paste", "Pegar"),
                "",
                hex("#22b8cf"),
                true,
            );
        if paste || paste_keys() {
            e.buf
                .push_str(crate::clipboard::text().unwrap_or_default().trim());
        }
        let empty = e.buf.trim().is_empty();
        let ok = self.market_button(
            x + w - 300.0,
            by,
            130.0,
            if token {
                tr3("Salvar", "Save", "Guardar")
            } else {
                "OK"
            },
            "",
            hex("#2ecc71"),
            !token || !empty,
        ) || is_key_pressed(KeyCode::Enter)
            || is_key_pressed(KeyCode::KpEnter);
        let cancel = self.market_button(
            x + w - 160.0,
            by,
            130.0,
            mt("Cancelar"),
            "",
            hex("#ff4d6d"),
            true,
        ) || is_key_pressed(KeyCode::Escape);
        if ok && !(token && empty) {
            let text = if empty {
                SUGGESTED[e.suggestion].0.to_string()
            } else {
                e.buf
            };
            self.market_answer(&e.ask, Some(&text));
        } else if !cancel {
            self.market_ui.entry = Some(e);
        }
    }

    fn market_type_into(&mut self, e: &mut TextEntry) {
        e.buf.push_str(&typed_text());
        if is_key_pressed(KeyCode::Backspace) {
            e.buf.pop();
            self.market_ui.backspace_hold = -0.4;
        } else if is_key_down(KeyCode::Backspace) {
            self.market_ui.backspace_hold += get_frame_time();
            if self.market_ui.backspace_hold > 0.05 {
                self.market_ui.backspace_hold = 0.0;
                e.buf.pop();
            }
        } else {
            self.market_ui.backspace_hold = 0.0;
        }
    }

    fn market_suggestions(&mut self, e: &mut TextEntry, x: f32, y: f32, w: f32) {
        self.ui.text(
            mt("Sugestões"),
            x + 30.0,
            y,
            18.0,
            hex("#a49cc0"),
            Align::Left,
            true,
        );
        for (i, (repo, desc)) in SUGGESTED.iter().enumerate() {
            let ry = y + 12.0 + i as f32 * 46.0;
            self.ui.adapted_row(x + 30.0, ry, w - 60.0, 40.0, true);
            if i == e.suggestion {
                self.ui
                    .adapted_highlight(("mkt.sug.x", "mkt.sug.y"), x + 30.0, ry, w - 60.0, 40.0);
            }
            self.ui
                .text(repo, x + 44.0, ry + 26.0, 20.0, WHITE, Align::Left, true);
            self.ui.text(
                desc,
                x + 330.0,
                ry + 26.0,
                16.0,
                hex("#a49cc0"),
                Align::Left,
                false,
            );
            if self.clicked_rect(x + 30.0, ry, w - 60.0, 40.0) {
                e.suggestion = i;
                e.buf = repo.to_string();
            }
        }
        let n = SUGGESTED.len();
        if self.c.pressed(nav::DOWN) {
            e.suggestion = (e.suggestion + 1) % n;
        }
        if self.c.pressed(nav::UP) {
            e.suggestion = (e.suggestion + n - 1) % n;
        }
    }
}

fn paste_keys() -> bool {
    let held = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
    crate::clipboard::SUPPORTED && held && is_key_pressed(KeyCode::V)
}
