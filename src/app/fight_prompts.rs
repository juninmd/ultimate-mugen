use super::*;
use crate::controls::Glyphs;
use crate::i18n::tr3;
use crate::keybinds::label;
use std::cell::Cell;
use ume_engine::input::k;

const FLAG: &str = "first-fight-prompts";
const HOLD_SECONDS: f32 = 0.4;
const STEP_TIMEOUT: f32 = 12.0;
const GAP_AFTER_HINT: f32 = 0.6;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Step {
    Guard,
    Charge,
    Transform,
    Special,
}

const STEPS: [Step; 4] = [Step::Guard, Step::Charge, Step::Transform, Step::Special];

#[derive(Clone, Copy, Debug)]
pub(super) struct Prompts {
    pub at: usize,
    pub shown: f32,
    pub held: f32,
    pub waited: f32,
}

impl Prompts {
    pub(super) fn new() -> Self {
        Prompts {
            at: 0,
            shown: 0.0,
            held: 0.0,
            waited: 0.0,
        }
    }

    pub(super) fn current(&self) -> Option<Step> {
        STEPS.get(self.at).copied()
    }

    fn done(&mut self) {
        self.at += 1;
        self.shown = 0.0;
        self.held = 0.0;
    }

    pub(super) fn advance(
        &mut self,
        dt: f32,
        bits: u32,
        facing: f32,
        can_charge: bool,
    ) -> Option<Step> {
        if !can_charge && self.current() == Some(Step::Charge) {
            self.done();
        }
        let step = self.current()?;
        self.shown += dt;
        let back = if facing >= 0.0 { k::L } else { k::R };
        let active = match step {
            Step::Guard => bits & (back | k::GUARD) != 0,
            Step::Charge => bits & k::S != 0,
            Step::Transform => bits & k::T != 0,
            Step::Special => bits & (k::D2 | k::W | k::E) != 0,
        };
        let hold_needed = matches!(step, Step::Guard | Step::Charge);
        if active && self.shown > 0.8 {
            self.held += dt;
            if !hold_needed || self.held >= HOLD_SECONDS {
                self.done();
                return self.current();
            }
        } else if !active {
            self.held = 0.0;
        }
        if self.shown >= STEP_TIMEOUT {
            self.done();
        }
        self.current()
    }
}

const TOUCH_LINES: [[&str; 3]; 4] = [
    [
        "Segure para trás do golpe para defender",
        "Hold away from the hit to guard",
        "Mantén atrás del golpe para defender",
    ],
    [
        "Carregue o ki para encher a barra",
        "Charge ki to fill the bar",
        "Carga ki para llenar la barra",
    ],
    [
        "DESP. abre a roda: aponte e bata para transformar",
        "AWAKE opens the wheel: aim and attack to transform",
        "DESP. abre la rueda: apunta y golpea para transformarte",
    ],
    [
        "ESP ou SUPER: especial rápido",
        "SP or SUPER: quick special",
        "ESP o SUPER: especial rápido",
    ],
];
const PAD_LINES: [[&str; 3]; 4] = [
    [
        "Segure para trás do golpe para defender",
        "Hold away from the hit to guard",
        "Mantén atrás del golpe para defender",
    ],
    [
        "Segure R3 para carregar ki",
        "Hold R3 to charge ki",
        "Mantén R3 para cargar ki",
    ],
    [
        "Segure Select, aponte a forma e solte",
        "Hold Select, aim at a form and release",
        "Mantén Select, apunta a la forma y suelta",
    ],
    [
        "Start: especial rápido",
        "Start: quick special",
        "Start: especial rápido",
    ],
];

thread_local! {
    static STATE: Cell<Option<Prompts>> = const { Cell::new(None) };
    static FINISHED: Cell<Option<bool>> = const { Cell::new(None) };
}

impl App {
    fn prompt_line(&self, step: Step, facing: f32) -> String {
        let table = if self.c.touch.enabled {
            Some(TOUCH_LINES)
        } else if matches!(self.c.glyphs, Glyphs::Pad(_)) {
            Some(PAD_LINES)
        } else {
            None
        };
        if let Some(rows) = table {
            let r = rows[step as usize];
            return tr3(r[0], r[1], r[2]).to_string();
        }
        let keys = &self.c.keys.slots[0];
        let back = label(keys[if facing >= 0.0 { 2 } else { 3 }]);
        let (charge, awake) = (label(keys[15]), label(keys[13]));
        let sp = format!(
            "{} {} {}",
            label(keys[10]),
            label(keys[11]),
            label(keys[12])
        );
        match step {
            Step::Guard => tr3(
                &format!("Segure {back} (para trás) para defender"),
                &format!("Hold {back} (away) to guard"),
                &format!("Mantén {back} (atrás) para defender"),
            )
            .into(),
            Step::Charge => tr3(
                &format!("Segure {charge} para carregar ki"),
                &format!("Hold {charge} to charge ki"),
                &format!("Mantén {charge} para cargar ki"),
            )
            .into(),
            Step::Transform => tr3(
                &format!("Segure {awake}, aponte a forma na roda e solte"),
                &format!("Hold {awake}, aim at a form on the wheel and release"),
                &format!("Mantén {awake}, apunta a la forma en la rueda y suelta"),
            )
            .into(),
            Step::Special => tr3(
                &format!("{sp}: especial rápido"),
                &format!("{sp}: quick special"),
                &format!("{sp}: especial rápido"),
            )
            .into(),
        }
    }

    pub(super) fn fight_prompts(&mut self, dt: f32) {
        if self.replaying.is_some()
            || matches!(
                self.mode,
                Mode::Watch | Mode::PowerArena | Mode::Arena3d | Mode::Versus
            )
            || self.player.matches > 0
        {
            return;
        }
        let finished = FINISHED.with(Cell::get).unwrap_or_else(|| {
            let done = crate::storage::read(FLAG).is_some();
            FINISHED.with(|f| f.set(Some(done)));
            done
        });
        if finished {
            return;
        }
        let Some(fighter) = self.session.as_ref().map(|s| s.commanded()) else {
            return;
        };
        let facing = fighter.facing;
        let mut state = STATE.with(Cell::get).unwrap_or_else(Prompts::new);
        state.waited += dt;
        if state.waited < GAP_AFTER_HINT {
            STATE.with(|s| s.set(Some(state)));
            return;
        }
        let bits = self.c.keys.bits(0, is_key_down)
            | self.c.pad_info.first().map_or(0, |p| p.bits)
            | self.c.touch.bits;
        let step = state.advance(dt, bits, facing, !self.c.touch.enabled);
        STATE.with(|s| s.set(Some(state)));
        match step {
            Some(step) => {
                let line = self.prompt_line(step, facing);
                let shown = self.fit_line(&line, 20.0, 900.0);
                self.hint_card(&shown, (state.shown / 0.4).clamp(0.0, 1.0));
            }
            None => {
                crate::storage::write(FLAG, "1");
                FINISHED.with(|f| f.set(Some(true)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Prompts, Step};
    use ume_engine::input::k;

    fn run(p: &mut Prompts, bits: u32, seconds: f32) -> Option<Step> {
        let mut at = p.current();
        for _ in 0..(seconds * 60.0) as usize {
            at = p.advance(1.0 / 60.0, bits, 1.0, true);
        }
        at
    }

    #[test]
    fn prompts_advance_only_when_the_action_is_done() {
        let mut p = Prompts::new();
        assert_eq!(run(&mut p, 0, 2.0), Some(Step::Guard));
        assert_eq!(run(&mut p, k::R, 2.0), Some(Step::Guard));
        assert_eq!(run(&mut p, k::L, 1.0), Some(Step::Charge));
        assert_eq!(run(&mut p, k::S, 1.0), Some(Step::Transform));
        assert_eq!(run(&mut p, k::T, 1.0), Some(Step::Special));
        assert_eq!(run(&mut p, k::D2, 1.0), None);
    }

    #[test]
    fn guard_side_follows_facing_and_charge_skips_on_touch() {
        let mut p = Prompts::new();
        for _ in 0..120 {
            p.advance(1.0 / 60.0, k::R, -1.0, false);
        }
        assert_eq!(p.current(), Some(Step::Transform));
    }

    #[test]
    fn a_stuck_prompt_times_out_instead_of_blocking() {
        let mut p = Prompts::new();
        assert_eq!(run(&mut p, 0, 13.0), Some(Step::Charge));
    }
}
