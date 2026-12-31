use super::*;
use crate::comic::{panel::Panel, INK};
use crate::i18n::tr3;
use ume_engine::matchs::{arena_tiles, ARENA_HALF_WIDTH};

struct Grid {
    top: f32,
    pitch: f32,
    chip: f32,
}

const ARENA_GRID: Grid = Grid {
    top: 128.0,
    pitch: 58.0,
    chip: 48.0,
};
const BOSS_GRID: Grid = Grid {
    top: 128.0,
    pitch: 70.0,
    chip: 56.0,
};
const CHIP_X: f32 = 430.0;
const CHIP_GAP: f32 = 14.0;
const CHIP_W: f32 = 112.0;
const SLIM_CHIP_W: f32 = 96.0;
const SLIM_FROM: usize = 7;
const NOTES_Y: f32 = 484.0;
const NOTES_H: f32 = 118.0;

impl App {
    fn arena_grid(&self) -> &'static Grid {
        if self.mode == Mode::Boss {
            &BOSS_GRID
        } else {
            &ARENA_GRID
        }
    }

    fn arena_chip(&self, (x, y, w, h): (f32, f32, f32, f32), label: &str, on: bool) -> bool {
        let hot = self.hover_rect(x, y, w, h);
        let tint = if on {
            Some(crate::tweaks::accent(0.9))
        } else if hot {
            Some(Color::new(1.0, 1.0, 1.0, 0.22))
        } else {
            None
        };
        self.ui.adapted_plate(x, y, w, h, tint);
        self.ui.text(
            label,
            x + w / 2.0,
            y + h / 2.0 + 9.0,
            24.0,
            if on { BLACK } else { WHITE },
            Align::Center,
            true,
        );
        self.clicked_rect(x, y, w, h)
    }

    pub(super) fn arena_row<T: PartialEq + Copy>(
        &mut self,
        row: usize,
        cur_row: usize,
        title: &str,
        values: &[(T, String)],
        now: T,
    ) -> Option<T> {
        let grid = self.arena_grid();
        let y = grid.top + row as f32 * grid.pitch;
        let ink = if cur_row == row {
            hex("#ffcc33")
        } else {
            hex("#c9c2e2")
        };
        self.ui.text(
            title,
            120.0,
            y + grid.chip / 2.0 + 10.0,
            26.0,
            ink,
            Align::Left,
            true,
        );
        let narrow = if values.len() >= SLIM_FROM {
            SLIM_CHIP_W
        } else {
            CHIP_W
        };
        let mut picked = None;
        let mut x = CHIP_X;
        for (value, label) in values {
            let w = narrow.max(label.chars().count() as f32 * 17.0 + 36.0);
            if self.arena_chip((x, y, w, grid.chip), label, *value == now) {
                picked = Some(*value);
            }
            x += w + CHIP_GAP;
        }
        picked
    }

    pub(super) fn arena_notes(&self) {
        Panel::note(&self.ui, Rect::new(120.0, NOTES_Y, VW - 240.0, NOTES_H), hex("#7d3cff"));
        let lines = [
            (field_line(&self.arena), self.arena.heavy()),
            if self.arena.teams > 2 {
                (crate::arena_rules::teams_line(self.arena.teams), false)
            } else {
                (map_line(self.arena.squad + self.arena.slots()), false)
            },
            (
                if self.arena.ring_out {
                    crate::arena_rules::rule_line(true)
                } else {
                    self.arena_guard_line()
                },
                false,
            ),
        ];
        for (n, (text, warns)) in lines.iter().enumerate() {
            let shown = self.fit_line(text, 18.0, VW - 280.0);
            let ink = if *warns {
                hex("#a3160f")
            } else {
                INK
            };
            self.ui.text(
                &shown,
                144.0,
                NOTES_Y + 36.0 + n as f32 * 31.0,
                18.0,
                ink,
                Align::Left,
                false,
            );
        }
    }

    pub(super) fn arena_guard_line(&self) -> String {
        if self.c.touch.enabled {
            return tr3(
                "Segure um lado para virar para o inimigo de lá. Recuar não defende: use baixo + trás.",
                "Hold a side to turn to the enemy over there. Walking back does not guard: use down + back.",
                "Mantén un lado para girar hacia el enemigo de allí. Retroceder no defiende: usa abajo + atrás.",
            )
            .to_string();
        }
        let key = crate::keybinds::label(self.c.keys.slots[0][crate::keybinds::GUARD]);
        tr3(
            &format!("Segure um lado para virar para o inimigo de lá. Recuar não defende: use {key} ou baixo + trás."),
            &format!("Hold a side to turn to the enemy over there. Walking back does not guard: use {key} or down + back."),
            &format!("Mantén un lado para girar hacia el enemigo de allí. Retroceder no defiende: usa {key} o abajo + atrás."),
        )
        .to_string()
    }
}

fn field_line(cfg: &super::arena_limits::ArenaCfg) -> String {
    let slots = cfg.slots();
    if cfg.heavy() {
        return tr3(
            &format!("{slots} inimigos em campo ao mesmo tempo pede um aparelho forte. Se ficar lento, volte para AUTO."),
            &format!("{slots} enemies on the field at once needs a strong device. If it gets slow, go back to AUTO."),
            &format!("{slots} enemigos en el campo a la vez pide un equipo potente. Si va lento, vuelve a AUTO."),
        )
        .to_string();
    }
    if slots == cfg.total {
        let (pt, en, es) = if slots == 1 {
            (
                "O inimigo já começa",
                "The enemy starts",
                "El enemigo ya empieza",
            )
        } else {
            (
                "Todos os inimigos já começam",
                "Every enemy starts",
                "Todos los enemigos ya empiezan",
            )
        };
        return tr3(
            &format!("{pt} em campo, longe do seu time."),
            &format!("{en} on the field, away from your squad."),
            &format!("{es} en el campo, lejos de tu equipo."),
        )
        .to_string();
    }
    tr3(
        &format!("No máximo {slots} inimigos ao mesmo tempo: quando um cai, outro entra em um ponto aleatório do cenário."),
        &format!("Up to {slots} enemies at once: when one falls another enters at a random spot of the stage."),
        &format!("Hasta {slots} enemigos a la vez: cuando uno cae, otro entra en un punto al azar del escenario."),
    )
    .to_string()
}

fn map_line(fighters: usize) -> String {
    let tiles = arena_tiles(fighters);
    let wide = (ARENA_HALF_WIDTH * 2.0) as u32 * tiles;
    tr3(
        &format!("Mapa: Reino do Vazio, {wide} px de largura. O minimapa mostra quem está fora da tela."),
        &format!("Map: Realm of the Void, {wide} px wide. The minimap shows who is off screen."),
        &format!("Mapa: Reino del Vacío, {wide} px de ancho. El minimapa muestra quién está fuera de pantalla."),
    )
    .to_string()
}

pub(super) fn rules() -> [(bool, String); 2] {
    [
        (false, tr3("VIDA", "LIFE", "VIDA").to_string()),
        (true, tr3("QUEDA", "RING OUT", "CAÍDA").to_string()),
    ]
}

pub(super) fn step_in(values: &[usize], now: usize, dir: i32) -> usize {
    let at = values.iter().position(|&v| v == now).unwrap_or(0) as i32;
    values[(at + dir).clamp(0, values.len() as i32 - 1) as usize]
}
