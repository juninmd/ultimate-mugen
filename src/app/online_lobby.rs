use super::*;
use crate::i18n::tr3;

pub(super) const ONLINE_SLOT: usize = 13;

#[cfg(not(target_arch = "wasm32"))]
impl App {
    pub(super) fn online_after_fight(&mut self, _: bool) -> bool {
        false
    }

    pub(super) fn open_online(&mut self) {
        self.audio.sfx("cancel");
        self.msg = tr3(
            "Online com sala está no navegador. No PC use --netplay 1 --peer <ip:porta>.",
            "Room-based online is in the browser. On desktop use --netplay 1 --peer <ip:port>.",
            "El online con sala está en el navegador. En PC usa --netplay 1 --peer <ip:puerto>.",
        )
        .into();
    }

    pub(super) async fn online_screen(&mut self) {
        self.screen = Screen::Menu { cur: ONLINE_SLOT };
    }
}

#[cfg(target_arch = "wasm32")]
impl App {
    pub(super) fn open_online(&mut self) {
        if !crate::web_online::available() {
            self.audio.sfx("cancel");
            self.msg = tr3(
                "Online indisponível: servidor de salas não configurado nesta versão.",
                "Online unavailable: no room server configured in this build.",
                "En línea no disponible: no hay servidor de salas en esta versión.",
            )
            .into();
            return;
        }
        let pick = self.online_fighters().first().copied().unwrap_or(0);
        let pick = if self.online_fighters().contains(&self.sel.0) {
            self.sel.0
        } else {
            pick
        };
        self.go(Screen::Online {
            pick,
            ready: false,
            row: 0,
        });
    }

    pub fn apply_room_link(&mut self) {
        let code = crate::web_online::link_room();
        if !code.is_empty() && crate::web_online::join(&code) {
            self.screen = Screen::Online {
                pick: 0,
                ready: false,
                row: 0,
            };
        }
    }

    pub(super) async fn online_screen(&mut self) {
        use crate::web_online::{self as net, Phase};
        let Screen::Online {
            mut pick,
            mut ready,
            mut row,
        } = self.screen
        else {
            return;
        };
        crate::screen_art::ScreenArt::Select.background(&self.ui);
        self.ui.motes(24, 0.8);
        let phase = net::phase();
        let code = net::code();
        self.ui.adapted_header("ONLINE", &code, VW);
        if self.c.pressed(nav::BACK) || is_key_pressed(KeyCode::Escape) {
            self.audio.sfx("cancel");
            self.online_leave();
            return;
        }
        match phase {
            Phase::Idle => {
                if self.c.pressed(nav::LEFT | nav::RIGHT) {
                    row ^= 1;
                    self.audio.sfx("select");
                }
                let create = (VW / 2.0 - 360.0, 300.0, 340.0, 76.0);
                let join = (VW / 2.0 + 20.0, 300.0, 340.0, 76.0);
                self.ui.adapted_button(
                    create.0,
                    create.1,
                    create.2,
                    create.3,
                    tr3("CRIAR SALA", "CREATE ROOM", "CREAR SALA"),
                    row == 0 || self.hover_rect(create.0, create.1, create.2, create.3),
                );
                self.ui.adapted_button(
                    join.0,
                    join.1,
                    join.2,
                    join.3,
                    tr3("ENTRAR COM CÓDIGO", "JOIN WITH CODE", "ENTRAR CON CÓDIGO"),
                    row == 1 || self.hover_rect(join.0, join.1, join.2, join.3),
                );
                self.online_note(tr3(
                    "Crie uma sala e mande o link para um amigo. A luta usa rollback: cada um joga no seu navegador.",
                    "Create a room and send the link to a friend. Fights use rollback: each player plays in their own browser.",
                    "Crea una sala y envía el enlace a un amigo. La pelea usa rollback: cada uno juega en su navegador.",
                ));
                let ok = self.c.pressed(nav::OK | nav::START);
                if self.clicked_rect(create.0, create.1, create.2, create.3) || (ok && row == 0) {
                    self.audio.sfx("confirm");
                    net::host();
                } else if self.clicked_rect(join.0, join.1, join.2, join.3) || (ok && row == 1) {
                    self.audio.sfx("confirm");
                    let typed = net::ask_code();
                    if !typed.is_empty() {
                        net::join(&typed);
                    }
                }
            }
            Phase::Open => {
                if let Some((fighters, stage)) = self.online_lobby(&mut pick, &mut ready) {
                    self.online_start(fighters, stage).await;
                    return;
                }
            }
            _ => self.online_wait(phase),
        }
        self.screen = Screen::Online { pick, ready, row };
    }
}
