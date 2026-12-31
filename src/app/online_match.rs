use super::online_note::go_note;
use super::*;
use std::cell::RefCell;

use super::online_lobby::ONLINE_SLOT;

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Room {
    pub remote: Option<String>,
    pub remote_ready: bool,
    pub announced: Option<(usize, bool)>,
    pub in_match: bool,
}

thread_local! {
    static ROOM: RefCell<Room> = RefCell::new(Room::default());
}

pub(super) fn room() -> Room {
    ROOM.with(|r| r.borrow().clone())
}

pub(super) fn update_room(f: impl FnOnce(&mut Room)) {
    ROOM.with(|r| f(&mut r.borrow_mut()));
}

impl App {
    pub(super) fn online_fighters(&self) -> Vec<usize> {
        (0..self.reg.chars.len())
            .filter(|&i| {
                (self.reg.showcase(i) || self.reg.chars[i].id.starts_with("mugen:bundled:"))
                    && !self.reg.chars[i].boss
            })
            .collect()
    }

    fn online_stages(&self) -> Vec<usize> {
        (0..self.reg.stages.len())
            .filter(|&i| !self.reg.stages[i].mugen)
            .collect()
    }

    pub(super) fn fighter_by_id(&self, id: &str) -> Option<usize> {
        self.online_fighters()
            .into_iter()
            .find(|&i| self.reg.chars[i].id == id)
    }

    pub(super) fn online_after_fight(&mut self, to_menu: bool) -> bool {
        if !room().in_match {
            return false;
        }
        update_room(|r| {
            r.in_match = false;
            r.remote_ready = false;
            r.announced = None;
        });
        self.session = None;
        self.replaying = None;
        if to_menu {
            self.online_leave();
        } else {
            let pick = if online_side() == 0 {
                self.sel.0
            } else {
                self.sel.1
            };
            self.screen = Screen::Online {
                pick,
                ready: false,
                row: 0,
            };
        }
        true
    }

    pub(super) fn online_leave(&mut self) {
        crate::web_online::close();
        update_room(|r| *r = Room::default());
        self.screen = Screen::Menu { cur: ONLINE_SLOT };
    }

    pub(super) fn online_host_go(&mut self, mine: usize) -> Option<([String; 2], String)> {
        let r = room();
        let theirs = r.remote.as_deref().and_then(|id| self.fighter_by_id(id))?;
        let stages = self.online_stages();
        let stage = *stages
            .get((js_sys::Math::random() * stages.len() as f64) as usize % stages.len().max(1))?;
        let fighters = [
            self.reg.chars[mine].id.clone(),
            self.reg.chars[theirs].id.clone(),
        ];
        let stage = self.reg.stages[stage].id.clone();
        crate::web_online::post(&go_note([&fighters[0], &fighters[1]], &stage));
        Some((fighters, stage))
    }

    pub(super) async fn online_start(&mut self, fighters: [String; 2], stage: String) {
        use crate::netlink::{NetLink, ROLLBACK_WINDOW};
        let (Some(c1), Some(c2)) = (
            self.fighter_by_id(&fighters[0]),
            self.fighter_by_id(&fighters[1]),
        ) else {
            self.msg = crate::i18n::tr3(
                "Lutador do adversário não existe nesta versão.",
                "Opponent fighter is missing in this version.",
                "El luchador del rival no existe en esta versión.",
            )
            .into();
            return;
        };
        let Some(stage) = self
            .online_stages()
            .into_iter()
            .find(|&i| self.reg.stages[i].id == stage)
        else {
            return;
        };
        let side = online_side();
        let config = crate::replays::NetplayConfig {
            side: side as i32,
            peer: format!("webrtc:{}", crate::web_online::code()),
            port: 0,
            delay: 2,
            rollback_window: ROLLBACK_WINDOW,
            players: 2,
            spectate: false,
        };
        match NetLink::player(
            crate::web_online::RtcSocket,
            side,
            crate::web_online::Peer,
            2,
            config,
        ) {
            Ok(link) => {
                update_room(|r| r.in_match = true);
                self.begin_net_fight((c1, c2, stage), link).await;
            }
            Err(e) => self.msg = format!("Online: {e}"),
        }
    }
}

pub(super) fn online_side() -> usize {
    crate::web_online::role()
}
