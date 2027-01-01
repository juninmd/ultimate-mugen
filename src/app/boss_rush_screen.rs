use crate::app::{App, Screen};
use crate::controls::nav;
use crate::gfx::*;
use crate::i18n::tr3;
use crate::modes::boss_rush::Phase;
use crate::ui::*;

impl App {
    pub(crate) fn boss_rush_screen(&mut self, dt: f32) {
        let Screen::BossRush { t } = self.screen else { return; };
        let Some(run) = super::boss_rush::with_run(|r| r.clone()) else { self.screen = Screen::Menu { cur: 17 }; return; };
        let t = t + dt;
        let reveal = (t * 3.0).min(1.0);
        let pulse = 0.72 + 0.28 * (t * 4.5).sin().abs();
        let accent = hex("#ff5a3d");
        crate::screen_art::ScreenArt::Tower.background(&self.ui);
        self.ui.motes(40, 1.0);
        self.ui.adapted_header(tr3("RUSH DE CHEFES", "BOSS RUSH", "RUSH DE JEFES"), &format!("{}/{}", run.wins(), run.total()), VW);
        let (lx, ly, lw, lh) = (56.0, 108.0, 470.0, 540.0);
        crate::menu_art::glass(&self.ui, lx, ly, lw, lh, reveal);
        self.ui.rect(lx, ly, lw * reveal, 4.0, accent);
        let hero = self.reg.chars.get(self.sel.0).map(|c| c.name.as_str()).unwrap_or("P1");
        let best = super::boss_rush::best();
        self.ui.text(&format!("{}: {}", tr3("LUTADOR", "FIGHTER", "LUCHADOR"), hero.to_uppercase()), lx + 24.0, ly + 44.0, 18.0, WHITE, Align::Left, true);
        self.ui.text(&format!("{}: {}  ·  {}: {}", tr3("PONTOS", "SCORE", "PUNTOS"), run.score, tr3("RECORDE", "BEST", "RÉCORD"), best), lx + 24.0, ly + 74.0, 17.0, hex("#ffcc33"), Align::Left, true);
        self.ui.text(&format!("{}: {}%", tr3("VIDA", "LIFE", "VIDA"), (run.life * 100.0).round() as i32), lx + 24.0, ly + 100.0, 16.0, hex("#8fe3a8"), Align::Left, true);
        if let Some(f) = run.current() {
            let [mr, mg, mb] = f.modifier.color();
            let mc = Color::new(mr, mg, mb, 1.0);
            self.ui.rect(lx + 24.0, ly + 128.0, lw - 48.0, 150.0, Color::new(0.10, 0.04, 0.06, 0.88));
            self.ui.rect(lx + 24.0, ly + 128.0, 5.0, 150.0, mc);
            let boss_name = self.reg.chars.get(f.char_idx).map(|c| c.name.as_str()).unwrap_or(&f.boss_id);
            self.ui.text(&format!("{} {}/{}", tr3("ALVO", "TARGET", "OBJETIVO"), run.cursor + 1, run.total()), lx + 42.0, ly + 158.0, 16.0, accent, Align::Left, true);
            self.ui.text_bold(&boss_name.to_uppercase(), lx + 42.0, ly + 196.0, 34.0, WHITE, BLACK, Align::Left);
            if let Some(p) = crate::boss::profile(&f.boss_id) {
                self.ui.text(p.epithet.shown(), lx + 42.0, ly + 224.0, 15.0, hex("#f0c9a8"), Align::Left, false);
                let mech = self.fit_line(p.mechanic.shown(), 14.0, lw - 90.0);
                self.ui.text(&mech, lx + 42.0, ly + 248.0, 14.0, hex("#c9c2e2"), Align::Left, false);
            }
            self.ui.text(&format!("{}: {}", tr3("MODIFICADOR", "MODIFIER", "MODIFICADOR"), f.modifier.label()), lx + 42.0, ly + 272.0, 16.0, mc, Align::Left, true);
        } else if run.phase == Phase::Victory {
            self.ui.text_bold(tr3("TODOS OS CHEFES CAÍRAM!", "ALL BOSSES DOWN!", "¡TODOS LOS JEFES CAÍDOS!"), lx + 24.0, ly + 190.0, 28.0, hex("#ffcc33"), BLACK, Align::Left);
            self.ui.text(&format!("{}: {}", tr3("PLACAR FINAL", "FINAL SCORE", "PUNTUACIÓN FINAL"), run.score), lx + 24.0, ly + 240.0, 22.0, WHITE, Align::Left, true);
        }
        let (status, action, col) = match run.phase {
            Phase::Ladder => (tr3("SUBA O RUSH", "CLIMB THE RUSH", "SUBE EL RUSH"), tr3("LUTAR [ENTER]", "FIGHT [ENTER]", "LUCHAR [ENTER]"), accent),
            Phase::Defeated => (tr3("O RUSH ACABOU", "THE RUSH ENDS", "EL RUSH TERMINÓ"), tr3("TENTAR DE NOVO [ENTER]", "RETRY [ENTER]", "REINTENTAR [ENTER]"), hex("#ff5c77")),
            Phase::Victory => (tr3("RUSH COMPLETO!", "RUSH COMPLETE!", "¡RUSH COMPLETO!"), tr3("VOLTAR [ENTER]", "BACK [ENTER]", "VOLVER [ENTER]"), hex("#ffcc33")),
        };
        self.ui.text_bold(status, lx + 24.0, ly + 430.0, 26.0, col, BLACK, Align::Left);
        let btn = (lx + 24.0, ly + 458.0, lw - 48.0, 48.0);
        let hot = self.hover_rect(btn.0, btn.1, btn.2, btn.3);
        self.slanted_button(btn, action, col, if hot { 1.0 } else { pulse });
        self.ui.text(tr3("[ESC] sair", "[ESC] quit", "[ESC] salir"), lx + 24.0, ly + 526.0, 14.0, hex("#a49cc0"), Align::Left, false);
        let (rx, ry, rw, rh) = (558.0, 108.0, 666.0, 540.0);
        crate::menu_art::glass(&self.ui, rx, ry, rw, rh, reveal);
        let count = run.fights.len().max(1);
        let row_h = ((rh - 24.0) / count as f32).min(62.0);
        for (i, f) in run.fights.iter().enumerate() {
            let y = ry + 12.0 + i as f32 * row_h;
            let cleared = i < run.cursor || run.phase == Phase::Victory;
            let active = i == run.cursor && run.phase != Phase::Victory;
            let failed = i == run.cursor && run.phase == Phase::Defeated;
            let [mr, mg, mb] = f.modifier.color();
            let mc = Color::new(mr, mg, mb, 1.0);
            let bg = if active { Color::new(0.45, 0.12, 0.10, 0.55) } else if cleared { Color::new(0.12, 0.30, 0.20, 0.45) } else { Color::new(1.0, 1.0, 1.0, 0.05) };
            self.ui.rect(rx + 14.0, y + 2.0, rw - 28.0, row_h - 6.0, bg);
            self.ui.rect(rx + 14.0, y + 2.0, 6.0, row_h - 6.0, if failed { hex("#ff5c77") } else { mc });
            let name = self.reg.chars.get(f.char_idx).map(|c| c.name.as_str()).unwrap_or(&f.boss_id);
            let badge = if cleared { tr3("CAÍDO", "DOWN", "CAÍDO") } else if failed { tr3("DERROTA", "DEFEAT", "DERROTA") } else if active { tr3("AGORA", "NOW", "AHORA") } else { tr3("À ESPERA", "WAITING", "ESPERA") };
            let name_col = if cleared { hex("#8fe3a8") } else if failed { hex("#ff8a9a") } else { WHITE };
            self.ui.text(&format!("#{}", i + 1), rx + 30.0, y + row_h * 0.55, 16.0, hex("#c9c2e2"), Align::Left, true);
            self.ui.text(&name.to_uppercase(), rx + 70.0, y + row_h * 0.55, 20.0, name_col, Align::Left, true);
            self.ui.text(f.modifier.label(), rx + rw - 120.0, y + row_h * 0.55, 13.0, mc, Align::Right, false);
            self.ui.text(badge, rx + rw - 24.0, y + row_h * 0.55, 13.0, if active { accent } else { hex("#a49cc0") }, Align::Right, active);
        }
        if self.c.pressed(nav::BACK) || is_key_pressed(KeyCode::Escape) { self.boss_rush_quit(); return; }
        if (self.c.pressed(nav::OK | nav::START) && t > 0.25) || self.clicked_rect(btn.0, btn.1, btn.2, btn.3) { self.audio.sfx("confirm"); self.boss_rush_confirm(); return; }
        self.screen = Screen::BossRush { t };
    }
}
