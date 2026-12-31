use crate::app::arcade;
use crate::app::{App, Screen};
use crate::controls::nav;
use crate::gfx::*;
use crate::i18n::tr3;
use crate::ui::*;

impl App {
    pub(super) fn boss_intro_card(&mut self, mut t: f32) {
        let boss = self
            .scene_boss(arcade::boss_intro::BOSS_INTRO)
            .or(self.boss_idx())
            .unwrap_or(self.sel.1);
        let phase = self.arcade_boss_phase().max(1);
        let boss_id = self.reg.chars[boss]
            .id
            .trim_start_matches("umf:")
            .to_string();
        let profile = crate::boss::profile(&boss_id);
        let total = profile.map_or(1, |p| p.phases.len());
        let phase_name = crate::boss::phase_name(&boss_id, phase).map(|n| n.shown().to_string());
        let epithet = profile
            .map(|p| p.epithet.shown().to_string())
            .unwrap_or_default();
        let boss_name = self.reg.chars[boss].name.clone();
        let color = rgb(self.reg.chars[boss].color);
        let stage = self.fight_stage_name().to_string();
        t += get_frame_time();
        self.ui
            .rect(0.0, 0.0, VW, VH, Color::new(0.02, 0.01, 0.03, 1.0));
        let glow = (0.10 + (t * 1.8).sin().abs() * 0.08).min(0.22);
        self.ui.rect(0.0, 0.0, VW, VH, alpha(color, glow * 0.35));
        let cx = VW * 0.5;
        let enter = (t * 2.4).min(1.0);
        let slide = (1.0 - enter) * 90.0;
        let bar_h = 84.0;
        self.ui
            .rect(0.0, 88.0 - slide, VW * enter, bar_h, alpha(color, 0.18));
        self.ui.rect(
            0.0,
            88.0 - slide + bar_h - 3.0,
            VW * enter,
            3.0,
            alpha(color, 0.9),
        );
        self.ui.rect(
            VW * (1.0 - enter),
            VH - 170.0 + slide,
            VW * enter,
            64.0,
            alpha(color, 0.12),
        );
        self.ui.rect(
            VW * (1.0 - enter),
            VH - 170.0 + slide,
            VW * enter,
            3.0,
            alpha(color, 0.75),
        );
        let label = if total > 1 {
            tr3("CHEFE FINAL", "FINAL BOSS", "JEFE FINAL")
        } else {
            tr3("CHEFE", "BOSS", "JEFE")
        };
        self.ui.text_bold(
            label,
            cx,
            62.0 - slide * 0.4,
            28.0,
            alpha(color, 0.95),
            BLACK,
            Align::Center,
        );
        let phase_label = match (total > 1, phase_name.as_deref()) {
            (true, Some(name)) => {
                format!("{} {phase}/{total} · {name}", tr3("FASE", "PHASE", "FASE"))
            }
            (true, None) => format!("{} {phase}/{total}", tr3("FASE", "PHASE", "FASE")),
            _ => tr3("CONFRONTO DECISIVO", "DECISIVE BATTLE", "BATALLA DECISIVA").to_string(),
        };
        self.ui.text(
            &phase_label,
            cx,
            128.0 - slide * 0.2,
            22.0,
            Color::new(1.0, 0.92, 0.72, 0.95),
            Align::Center,
            true,
        );
        let name_y = 292.0;
        self.ui.text_bold(
            &boss_name.to_uppercase(),
            cx + 3.0,
            name_y + 4.0,
            84.0,
            Color::new(0.0, 0.0, 0.0, 0.55),
            Color::new(0.0, 0.0, 0.0, 0.0),
            Align::Center,
        );
        self.ui.text_bold(
            &boss_name.to_uppercase(),
            cx,
            name_y,
            84.0,
            Color::new(1.0, 0.96, 0.90, enter),
            color,
            Align::Center,
        );
        if !epithet.is_empty() {
            self.ui.text(
                &epithet,
                cx,
                364.0,
                28.0,
                alpha(color, 0.92),
                Align::Center,
                true,
            );
        }
        let stage_label = format!("{}  {stage}", tr3("ARENA:", "ARENA:", "ARENA:"));
        self.ui.text(
            &stage_label,
            cx,
            VH - 140.0 + slide * 0.3,
            22.0,
            Color::new(0.90, 0.90, 0.94, 0.88),
            Align::Center,
            false,
        );
        let pulse = 0.45 + ((t * 3.0).sin() * 0.5 + 0.5) * 0.55;
        self.ui.text(
            tr3(
                "ENTER / A  ·  encarar o chefe",
                "ENTER / A  ·  face the boss",
                "ENTER / A  ·  enfrentar al jefe",
            ),
            cx,
            VH - 52.0,
            18.0,
            Color::new(1.0, 1.0, 1.0, pulse),
            Align::Center,
            false,
        );
        let portrait_x = cx;
        let portrait_y = 470.0;
        let portrait_h = 150.0;
        self.ui.rect(
            portrait_x - 180.0,
            portrait_y - portrait_h * 0.5,
            360.0,
            portrait_h,
            alpha(color, 0.08),
        );
        self.ui.rect_lines(
            portrait_x - 180.0,
            portrait_y - portrait_h * 0.5,
            360.0,
            portrait_h,
            2.0,
            alpha(color, 0.45),
        );
        let mark = boss_name.chars().next().unwrap_or('?').to_string();
        self.ui.text_bold(
            &mark,
            portrait_x,
            portrait_y - 10.0,
            96.0,
            alpha(color, 0.20),
            Color::new(0.0, 0.0, 0.0, 0.0),
            Align::Center,
        );
        self.ui.text_bold(
            &boss_name.to_uppercase(),
            portrait_x,
            portrait_y + 18.0,
            24.0,
            alpha(color, 0.35),
            BLACK,
            Align::Center,
        );
        if let Some(profile) = profile {
            let mechanic = profile.mechanic.shown();
            if !mechanic.is_empty() {
                self.ui.text(
                    mechanic,
                    cx,
                    560.0,
                    18.0,
                    Color::new(0.82, 0.82, 0.90, 0.78),
                    Align::Center,
                    false,
                );
            }
        }
        let auto = t > 3.6;
        let skip = auto
            || self.c.pressed(nav::OK | nav::START)
            || self.tap_any()
            || is_key_pressed(KeyCode::Space);
        if skip {
            self.audio.sfx("select");
            let next = self.phase_scene(self.arcade_boss_phase().max(1));
            self.screen = Screen::Cutscene {
                kind: next,
                page: 0,
                t: 0.0,
            };
            return;
        }
        self.screen = Screen::Cutscene {
            kind: arcade::boss_intro::BOSS_INTRO,
            page: 0,
            t,
        };
    }
}
