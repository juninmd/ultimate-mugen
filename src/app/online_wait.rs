use super::*;
use crate::i18n::tr3;

impl App {
    pub(super) fn online_note(&self, text: &str) {
        crate::menu_art::glass(&self.ui, 160.0, 500.0, VW - 320.0, 96.0, 1.0);
        for (n, line) in self
            .wrap_note(text, 18.0, VW - 380.0)
            .iter()
            .take(2)
            .enumerate()
        {
            self.ui.text(
                line,
                VW / 2.0,
                538.0 + n as f32 * 30.0,
                18.0,
                hex("#c9c2e2"),
                Align::Center,
                false,
            );
        }
    }

    fn wrap_note(&self, text: &str, size: f32, width: f32) -> Vec<String> {
        let mut lines = vec![String::new()];
        for word in text.split(' ') {
            let last = lines.last_mut().expect("lines starts non-empty");
            let candidate = if last.is_empty() {
                word.to_string()
            } else {
                format!("{last} {word}")
            };
            if self.fit_line(&candidate, size, width) == candidate || last.is_empty() {
                *last = candidate;
            } else {
                lines.push(word.to_string());
            }
        }
        lines
    }

    pub(super) fn online_wait(&mut self, phase: crate::web_online::Phase) {
        use crate::web_online::{self as net, Phase};
        let (status, color) = match phase {
            Phase::Joining => (
                tr3(
                    "CONECTANDO AO SERVIDOR…",
                    "CONNECTING TO SERVER…",
                    "CONECTANDO AL SERVIDOR…",
                )
                .to_string(),
                hex("#ffcc33"),
            ),
            Phase::Waiting => (
                tr3(
                    "AGUARDANDO ADVERSÁRIO…",
                    "WAITING FOR OPPONENT…",
                    "ESPERANDO AL RIVAL…",
                )
                .to_string(),
                hex("#ffcc33"),
            ),
            Phase::Connecting => (
                tr3(
                    "CONECTANDO AO ADVERSÁRIO…",
                    "CONNECTING TO OPPONENT…",
                    "CONECTANDO CON EL RIVAL…",
                )
                .to_string(),
                hex("#22e8ff"),
            ),
            Phase::Closed => (
                tr3(
                    "O ADVERSÁRIO SAIU DA SALA",
                    "YOUR OPPONENT LEFT THE ROOM",
                    "EL RIVAL SALIÓ DE LA SALA",
                )
                .to_string(),
                hex("#ff4d6d"),
            ),
            _ => (online_error(&net::error()), hex("#ff4d6d")),
        };
        let code = net::code();
        if !code.is_empty() && matches!(phase, Phase::Joining | Phase::Waiting | Phase::Connecting)
        {
            self.ui.text(
                tr3("SALA", "ROOM", "SALA"),
                VW / 2.0,
                200.0,
                22.0,
                hex("#c9c2e2"),
                Align::Center,
                true,
            );
            self.ui
                .text(&code, VW / 2.0, 290.0, 84.0, WHITE, Align::Center, true);
            let chip = (VW / 2.0 - 170.0, 350.0, 340.0, 56.0);
            let hot = self.hover_rect(chip.0, chip.1, chip.2, chip.3);
            self.ui.adapted_button(
                chip.0,
                chip.1,
                chip.2,
                chip.3,
                tr3(
                    "COMPARTILHAR LINK (C)",
                    "SHARE LINK (C)",
                    "COMPARTIR ENLACE (C)",
                ),
                hot,
            );
            if self.clicked_rect(chip.0, chip.1, chip.2, chip.3) || is_key_pressed(KeyCode::C) {
                self.audio.sfx("confirm");
                net::share();
                self.msg = tr3(
                    "Link da sala pronto para enviar.",
                    "Room link ready to send.",
                    "Enlace de la sala listo para enviar.",
                )
                .into();
            }
        }
        self.ui
            .text(&status, VW / 2.0, 462.0, 24.0, color, Align::Center, true);
        let hint = if matches!(phase, Phase::Error | Phase::Closed) {
            tr3(
                "ENTER volta para criar ou entrar em outra sala.",
                "ENTER goes back to create or join another room.",
                "ENTER vuelve para crear o entrar en otra sala.",
            )
        } else {
            tr3(
                "A sala expira em 10 minutos. ESC cancela.",
                "The room expires in 10 minutes. ESC cancels.",
                "La sala expira en 10 minutos. ESC cancela.",
            )
        };
        self.online_note(hint);
        if matches!(phase, Phase::Error | Phase::Closed) && self.c.pressed(nav::OK | nav::START) {
            self.audio.sfx("confirm");
            net::close();
            super::online_match::update_room(|r| *r = Default::default());
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn online_error(code: &str) -> String {
    match code {
        "no-server" => tr3(
            "SERVIDOR DE SALAS NÃO CONFIGURADO",
            "ROOM SERVER NOT CONFIGURED",
            "SERVIDOR DE SALAS NO CONFIGURADO",
        )
        .into(),
        "no-webrtc" => tr3(
            "ESTE NAVEGADOR NÃO SUPORTA WEBRTC",
            "THIS BROWSER DOES NOT SUPPORT WEBRTC",
            "ESTE NAVEGADOR NO ADMITE WEBRTC",
        )
        .into(),
        "bad-code" => tr3(
            "CÓDIGO DE SALA INVÁLIDO",
            "INVALID ROOM CODE",
            "CÓDIGO DE SALA NO VÁLIDO",
        )
        .into(),
        "ice" => tr3(
            "SEM CAMINHO DE REDE ATÉ O ADVERSÁRIO",
            "NO NETWORK PATH TO THE OPPONENT",
            "SIN RUTA DE RED HASTA EL RIVAL",
        )
        .into(),
        "room expired" => tr3("A SALA EXPIROU", "THE ROOM EXPIRED", "LA SALA EXPIRÓ").into(),
        _ => tr3(
            "NÃO FOI POSSÍVEL CONECTAR",
            "COULD NOT CONNECT",
            "NO SE PUDO CONECTAR",
        )
        .into(),
    }
}
