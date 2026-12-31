use super::*;
use crate::controls::Glyphs;
use crate::i18n::tr3;
use crate::keybinds::label;
use std::cell::Cell;

const FLAG: &str = "onboarding-done";
pub(super) const VERSUS_SLOT: usize = 3;
const CARD: (f32, f32, f32, f32) = (648.0, 140.0, 592.0, 252.0);

const TOUCH_LINES: [[&str; 3]; 4] = [
    [
        "Direcional mover · segure para trás do golpe para defender",
        "Stick to move · hold away from the hit to guard",
        "Palanca para moverte · mantén atrás del golpe para defender",
    ],
    [
        "X Y socos · A B chutes",
        "X Y punches · A B kicks",
        "X Y puños · A B patadas",
    ],
    [
        "ESP e SUPER: especiais rápidos",
        "SP and SUPER: quick specials",
        "ESP y SUPER: especiales rápidos",
    ],
    [
        "DESP. abre a roda de transformações · II pausa e lista de golpes",
        "AWAKE opens the transformation wheel · II pauses with the move list",
        "DESP. abre la rueda de transformaciones · II pausa y lista de golpes",
    ],
];
const PAD_LINES: [[&str; 3]; 4] = [
    [
        "Direcional/analógico mover · segure para trás do golpe para defender",
        "D-pad/stick to move · hold away from the hit to guard",
        "Cruceta/palanca para moverte · mantén atrás del golpe para defender",
    ],
    [
        "Botões frontais: socos e chutes",
        "Face buttons: punches and kicks",
        "Botones frontales: puños y patadas",
    ],
    [
        "Start: especial rápido · Select: roda de transformações",
        "Start: quick special · Select: transformation wheel",
        "Start: especial rápido · Select: rueda de transformaciones",
    ],
    [
        "R3 carrega ki · pausa mostra a lista de golpes",
        "R3 charges ki · pause shows the move list",
        "R3 carga ki · la pausa muestra la lista de golpes",
    ],
];

thread_local! {
    static DONE: Cell<Option<bool>> = const { Cell::new(None) };
}

pub(super) fn is_first_run(flag: Option<&str>, matches: u32) -> bool {
    flag.is_none() && matches == 0
}

pub(super) fn quick_pick(pool: &[usize], stages: &[usize]) -> Option<(usize, usize, usize)> {
    let first = *pool.first()?;
    let rival = pool.iter().copied().find(|&i| i != first).unwrap_or(first);
    Some((first, rival, *stages.first()?))
}

fn mark_done() {
    crate::storage::write(FLAG, "1");
    DONE.with(|d| d.set(Some(true)));
}

impl App {
    pub(super) fn onboarding_active(&self) -> bool {
        if let Some(done) = DONE.with(Cell::get) {
            return !done;
        }
        let active = is_first_run(crate::storage::read(FLAG).as_deref(), self.player.matches);
        if !active {
            mark_done();
        } else {
            DONE.with(|d| d.set(Some(false)));
        }
        active
    }

    pub(super) fn start_quick_fight(&mut self) {
        let pool: Vec<usize> = (0..self.reg.chars.len())
            .filter(|&i| !self.reg.chars[i].boss && !self.reg.chars[i].mugen)
            .collect();
        let pool = if pool.is_empty() {
            self.playable()
        } else {
            pool
        };
        let stages: Vec<usize> = (0..self.reg.stages.len())
            .filter(|&i| !self.reg.stages[i].mugen)
            .collect();
        let stages = if stages.is_empty() {
            (0..self.reg.stages.len()).collect()
        } else {
            stages
        };
        let Some(pick) = quick_pick(&pool, &stages) else {
            return;
        };
        mark_done();
        self.ai_level = 1;
        self.sel = pick;
        self.set_mode(Mode::Cpu);
        menu_return::remember(VERSUS_SLOT);
        self.go(Screen::Vs { t: 0.0, step: 0 });
    }

    fn how_to_lines(&self) -> [String; 4] {
        let table = if self.c.touch.enabled {
            Some(TOUCH_LINES)
        } else if matches!(self.c.glyphs, Glyphs::Pad(_)) {
            Some(PAD_LINES)
        } else {
            None
        };
        if let Some(rows) = table {
            return rows.map(|r| tr3(r[0], r[1], r[2]).to_string());
        }
        let k = &self.c.keys.slots[0];
        let dirs = if k[..4] == [KeyCode::Up, KeyCode::Down, KeyCode::Left, KeyCode::Right] {
            tr3("Setas", "Arrows", "Flechas").to_string()
        } else {
            format!(
                "{} {} {} {}",
                label(k[0]),
                label(k[1]),
                label(k[2]),
                label(k[3])
            )
        };
        let (p, c) = (
            format!("{} {} {}", label(k[4]), label(k[5]), label(k[6])),
            format!("{} {} {}", label(k[7]), label(k[8]), label(k[9])),
        );
        let sp = format!("{} {} {}", label(k[10]), label(k[11]), label(k[12]));
        let (charge, awake) = (label(k[15]), label(k[13]));
        [
            tr3(
                &format!("{dirs} mover · segure para trás do golpe para defender"),
                &format!("{dirs} move · hold away from the hit to guard"),
                &format!("{dirs} moverte · mantén atrás del golpe para defender"),
            )
            .into(),
            tr3(
                &format!("Socos {p} · Chutes {c}"),
                &format!("Punches {p} · Kicks {c}"),
                &format!("Puños {p} · Patadas {c}"),
            )
            .into(),
            tr3(
                &format!("{sp} especial rápido"),
                &format!("{sp} quick special"),
                &format!("{sp} especial rápido"),
            )
            .into(),
            tr3(
                &format!("{charge} carrega ki · {awake} transforma · P pausa e mostra os golpes"),
                &format!("{charge} charges ki · {awake} transforms · P pauses and lists moves"),
                &format!("{charge} carga ki · {awake} transforma · P pausa y muestra los golpes"),
            )
            .into(),
        ]
    }

    pub(super) fn onboarding_menu(&mut self) -> bool {
        if !self.onboarding_active() {
            return false;
        }
        let (x, y) = menu_tiles::tile_rect(VERSUS_SLOT);
        let pulse = 0.55 + 0.45 * (self.ui.t * 4.0).sin().abs();
        self.ui.rect_lines(
            x - 4.0,
            y - 4.0,
            263.0,
            53.0,
            3.0,
            Color::new(1.0, 0.8, 0.2, pulse),
        );
        let (cx, cy, cw, ch) = CARD;
        self.ui.adapted_glass(cx, cy, cw, ch, hex("#ffcc33"), 0.96);
        self.ui.text(
            tr3(
                "PRIMEIRA VEZ AQUI?",
                "FIRST TIME HERE?",
                "¿PRIMERA VEZ AQUÍ?",
            ),
            cx + 24.0,
            cy + 40.0,
            26.0,
            hex("#ffcc33"),
            Align::Left,
            true,
        );
        self.ui.text(
            tr3("Como jogar", "How to play", "Cómo jugar"),
            cx + cw - 24.0,
            cy + 40.0,
            20.0,
            hex("#a49cc0"),
            Align::Right,
            true,
        );
        for (i, line) in self.how_to_lines().iter().enumerate() {
            let shown = self.fit_line(line, 19.0, cw - 48.0);
            self.ui.text(
                &shown,
                cx + 24.0,
                cy + 78.0 + i as f32 * 28.0,
                19.0,
                WHITE,
                Align::Left,
                false,
            );
        }
        let (bx, by, bw, bh) = (cx + 24.0, cy + ch - 62.0, cw - 48.0, 46.0);
        let hover = self.hover_rect(bx, by, bw, bh);
        self.ui.rect(
            bx,
            by,
            bw,
            bh,
            if hover {
                hex("#ffd94d")
            } else {
                hex("#ffcc33")
            },
        );
        self.ui.text(
            tr3(
                "JOGAR AGORA · Versus CPU fácil",
                "PLAY NOW · Easy Versus CPU",
                "JUGAR AHORA · Versus CPU fácil",
            ),
            bx + bw / 2.0,
            by + 31.0,
            22.0,
            hex("#12051f"),
            Align::Center,
            true,
        );
        self.clicked_rect(bx, by, bw, bh)
    }
}

#[cfg(test)]
mod tests {
    use super::{is_first_run, quick_pick};

    #[test]
    fn first_run_needs_no_flag_and_no_matches() {
        assert!(is_first_run(None, 0));
        assert!(!is_first_run(Some("1"), 0));
        assert!(!is_first_run(None, 3));
    }

    #[test]
    fn quick_pick_preselects_a_distinct_rival_and_a_stage() {
        assert_eq!(quick_pick(&[4, 7, 9], &[2, 5]), Some((4, 7, 2)));
        assert_eq!(quick_pick(&[4], &[2]), Some((4, 4, 2)));
        assert_eq!(quick_pick(&[], &[2]), None);
        assert_eq!(quick_pick(&[4], &[]), None);
    }
}
