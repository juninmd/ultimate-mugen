use super::*;
use crate::i18n::tr3;
#[cfg(target_arch = "wasm32")]
use crate::replays::StoredReplay;
#[cfg(target_arch = "wasm32")]
use std::cell::RefCell;

#[cfg(target_arch = "wasm32")]
const WAIT_SECONDS: f32 = 20.0;
const CHIP: (f32, f32, f32, f32) = (480.0, 446.0, 300.0, 36.0);

#[cfg(target_arch = "wasm32")]
thread_local! {
    static PENDING: RefCell<Option<(StoredReplay, f32)>> = const { RefCell::new(None) };
}

pub(super) fn shareable(mode: Mode) -> bool {
    matches!(mode, Mode::Arcade | Mode::Cpu | Mode::Versus | Mode::Watch)
}

impl App {
    pub(super) fn start_stored_replay(&mut self, r: Replay) {
        crate::app::replay_seek::clear();
        self.mode = r.mode;
        self.sel = r.sel;
        self.team = r.team.clone();
        self.pal = r.pal;
        self.team_pal = r.team_pal.clone();
        self.arcade = None;
        self.replaying = Some(r);
        self.ghost = None;
        self.audio.stop_music();
        self.screen = Screen::Vs { t: 0.0, step: 0 };
    }

    #[cfg(target_arch = "wasm32")]
    pub fn apply_replay_link(&mut self) {
        let Some(text) = web::take_hash_replay() else {
            return;
        };
        match crate::replay_link::decode(&text) {
            Ok(replay) => PENDING.with(|p| *p.borrow_mut() = Some((replay, 0.0))),
            Err(e) => self.msg = e,
        }
    }

    #[cfg(target_arch = "wasm32")]
    pub(super) fn resolve_replay_link(&mut self, dt: f32) {
        let Some((stored, waited)) = PENDING.with(|p| p.borrow_mut().take()) else {
            return;
        };
        let waited = waited + dt;
        match self.replay_from_stored(&stored) {
            Ok(r) => self.start_stored_replay(r),
            Err(_) if waited < WAIT_SECONDS => {
                PENDING.with(|p| *p.borrow_mut() = Some((stored, waited)))
            }
            Err(e) => self.msg = e,
        }
    }

    pub(super) fn results_share_chip(&mut self) {
        if !cfg!(target_arch = "wasm32") || !shareable(self.mode) {
            return;
        }
        let Some(r) = self.last_fight.clone() else {
            return;
        };
        let (x, y, w, h) = CHIP;
        let hover = self.hover_rect(x, y, w, h);
        self.ui.adapted_plate(
            x,
            y,
            w,
            h,
            Some(alpha(hex("#22e8ff"), if hover { 0.85 } else { 0.45 })),
        );
        let label = tr3(
            "COMPARTILHAR REPLAY (C)",
            "SHARE REPLAY (C)",
            "COMPARTIR REPETICIÓN (C)",
        );
        self.ui.text(
            label,
            x + w / 2.0,
            y + 24.0,
            15.0,
            WHITE,
            Align::Center,
            true,
        );
        if !self.tapped_in(x, y, w, h) && !is_key_pressed(KeyCode::C) {
            return;
        }
        let label = self.fight_label(&r);
        let Some(stored) = self.stored_replay(&r, label) else {
            return;
        };
        self.audio.sfx("confirm");
        self.msg = if web::share(&crate::replay_link::encode(&stored)) {
            tr3(
                "Link do replay pronto para enviar.",
                "Replay link ready to send.",
                "Enlace de la repetición listo para enviar.",
            )
            .into()
        } else {
            tr3(
                "Não foi possível compartilhar o replay.",
                "Could not share the replay.",
                "No se pudo compartir la repetición.",
            )
            .into()
        };
    }
}

#[cfg(target_arch = "wasm32")]
mod web {
    use js_sys::{Function, Reflect};
    use wasm_bindgen::{JsCast, JsValue};

    fn get(target: &JsValue, key: &str) -> Option<JsValue> {
        Reflect::get(target, &key.into())
            .ok()
            .filter(|v| !v.is_undefined() && !v.is_null())
    }

    pub fn take_hash_replay() -> Option<String> {
        let global = js_sys::global();
        let location = get(&global, "location")?;
        let hash = get(&location, "hash")?.as_string()?;
        let link = hash.strip_prefix("#r=")?.to_string();
        let clean = format!(
            "{}{}",
            get(&location, "pathname")?.as_string()?,
            get(&location, "search")
                .and_then(|s| s.as_string())
                .unwrap_or_default()
        );
        if let Some(history) = get(&global, "history") {
            if let Some(f) =
                get(&history, "replaceState").and_then(|f| f.dyn_into::<Function>().ok())
            {
                let _ = f.call3(&history, &JsValue::NULL, &"".into(), &clean.into());
            }
        }
        Some(link)
    }

    pub fn share(link: &str) -> bool {
        let global = js_sys::global();
        let Some(f) = get(&global, "ume_share_replay").and_then(|f| f.dyn_into::<Function>().ok())
        else {
            return false;
        };
        f.call1(&global, &link.into()).is_ok()
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod web {
    pub fn share(_: &str) -> bool {
        false
    }
}
