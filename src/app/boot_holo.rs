use super::*;
use crate::i18n::tr3;
use reveal::GateReveal;
use stall::Stall;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::atomic::Ordering::Relaxed;
use std::sync::{Mutex, MutexGuard};

mod reveal;
mod stall;

static GATE: Mutex<GateReveal> = Mutex::new(GateReveal::new());

fn gate() -> MutexGuard<'static, GateReveal> {
    GATE.lock().unwrap_or_else(|e| e.into_inner())
}

pub(super) fn request_warm() {
    gate().request();
}

const MAX_CARDS: usize = 240;
const BUDGET_SECS: f64 = 1.6;
const SLICE_SECS: f64 = 0.012;
const CARDS_PER_SEC: f64 = 45.0;
const EXTERNAL_TIMEOUT: f64 = 20.0;
const LOADING_SLICE: std::time::Duration = std::time::Duration::from_millis(40);

impl App {
    fn gate_plan(&self) -> Vec<(usize, usize, usize)> {
        (0..self.reg.chars.len())
            .filter(|&i| !self.reg.chars[i].boss)
            .take(MAX_CARDS)
            .map(|i| (0, 0, i))
            .collect()
    }

    pub(crate) fn holo_gate_draw(&mut self, p: f32, label: &str) -> bool {
        self.reg.reap_streams();
        let plan = self.gate_plan();
        let slice = ume_shell::Clock::now();
        let mut cur = gate().warm_from(plan.len());
        while cur < plan.len() && slice.elapsed().as_secs_f64() < SLICE_SECS {
            self.warm_portrait(plan[cur].2);
            cur += 1;
        }
        let shown = gate().advance(cur, cur, plan.len());
        self.holo_mosaic_screen(&plan, shown, p, label);
        cur >= plan.len()
    }

    pub(super) fn holo_gate_frame(&mut self) -> bool {
        if matches!(
            self.screen,
            Screen::Fight | Screen::Vs { .. } | Screen::Results { .. } | Screen::Cutscene { .. }
        ) {
            gate().hide();
            return false;
        }
        #[cfg(not(target_arch = "wasm32"))]
        let import = (!self.import_jobs.is_empty()).then(|| self.import_gate_label());
        #[cfg(target_arch = "wasm32")]
        let import: Option<(f32, String)> = None;
        if import.is_none() && !gate().pending() {
            gate().hide();
            return false;
        }
        let importing = import.is_some();
        let (p, label) = import.unwrap_or((
            1.0,
            tr3(
                "Preparando lutadores…",
                "Preparing fighters…",
                "Preparando luchadores…",
            )
            .into(),
        ));
        let warmed = self.holo_gate_draw(p, &label);
        if !importing && warmed {
            gate().finish();
        }
        true
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn import_gate_label(&self) -> (f32, String) {
        let (done, total, cur) = match &self.import_progress {
            Some(p) => (
                p.done.load(Relaxed),
                p.total.load(Relaxed),
                p.current_name.lock().map(|s| s.clone()).unwrap_or_default(),
            ),
            None => (0, 0, String::new()),
        };
        let ratio = if total > 0 {
            (done as f32 / total as f32).clamp(0.0, 1.0)
        } else {
            0.15 + 0.15 * (self.ui.t * 3.0).sin().abs()
        };
        let head = tr3(
            "Importando recursos MUGEN",
            "Importing MUGEN resources",
            "Importando recursos MUGEN",
        );
        let name = if cur.is_empty() {
            String::new()
        } else {
            format!(" · {cur}")
        };
        (ratio, format!("{head}{name} ({done}/{total})"))
    }

    async fn boot_external(&mut self) {
        gate().request();
        let mut stall = Stall::new(get_time(), EXTERNAL_TIMEOUT);
        while self.market.loading_installed()
            && !stall.gave_up(get_time(), self.market.installed_progress().0)
        {
            self.market.poll();
            if self.market.has_registry_work()
                && self.market.apply_for(&mut self.reg, LOADING_SLICE)
            {
                self.after_registry_change();
            }
            let (done, total) = self.market.installed_progress();
            self.ui.begin();
            let label = tr3(
                "Carregando pacotes instalados…",
                "Loading installed packs…",
                "Cargando paquetes instalados…",
            );
            self.holo_gate_draw(
                0.9 * done as f32 / total.max(1) as f32,
                &format!("{label} {done}/{total}"),
            );
            next_frame().await;
        }
    }

    pub(super) async fn boot_mosaic(&mut self) {
        self.boot_external().await;
        let plan = self.gate_plan();
        let label = tr3(
            "Preparando lutadores…",
            "Preparing fighters…",
            "Preparando luchadores…",
        );
        let started = get_time();
        let base = gate().shown(plan.len());
        let mut done = gate().warm_from(plan.len());
        let mut shown = base;
        while (shown < plan.len() || done < plan.len()) && get_time() - started < BUDGET_SECS {
            self.reg.reap_streams();
            let slice = ume_shell::Clock::now();
            while done < plan.len() && slice.elapsed().as_secs_f64() < SLICE_SECS {
                self.warm_portrait(plan[done].2);
                done += 1;
            }
            let paced = base + ((get_time() - started) * CARDS_PER_SEC) as usize;
            shown = gate().advance(done, done.min(paced), plan.len());
            self.ui.begin();
            let p = 0.9 + 0.1 * shown as f32 / plan.len() as f32;
            self.holo_mosaic_screen(&plan, shown, p, label);
            next_frame().await;
        }
        let menu_label = tr3(
            "Preparando o menu…",
            "Preparing the menu…",
            "Preparando el menú…",
        );
        for item in 0..MENU.len() {
            self.reg.reap_streams();
            self.menu_fighter_load(item, 1.0);
            self.ui.begin();
            self.menu_fighter_draw(item, 0.02, 0.0);
            self.holo_mosaic_screen(&plan, plan.len(), 1.0, menu_label);
            next_frame().await;
        }
        self.reg.reap_streams();
        self.ui.begin();
        self.holo_mosaic_screen(&plan, plan.len(), 1.0, tr3("Pronto!", "Ready!", "¡Listo!"));
        next_frame().await;
        gate().finish();
    }

    fn warm_portrait(&self, index: usize) {
        let entry = &self.reg.chars[index];
        if entry.mugen {
            entry.stream_portrait();
        } else {
            let _ = entry.tile_portrait(1);
        }
    }
}
