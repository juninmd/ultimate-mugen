use crate::gfx::*;
use crate::i18n::tr3;
use crate::ui::{hex, Align};
use ume_engine::chardef::Animation;
use ume_engine::fighter::Fighter;
use ume_engine::input::k;

pub fn push_input(entries: &mut Vec<(u32, u16)>, bits: u32, cap: usize) {
    match entries.last_mut() {
        Some(last) if last.0 == bits => last.1 = (last.1 + 1).min(99),
        _ => {
            entries.push((bits, 1));
            while entries.len() > cap.max(1) {
                entries.remove(0);
            }
        }
    }
}

pub fn history_visible(show_inputs: bool, entries: usize) -> bool {
    show_inputs && entries > 0
}

pub fn notation(bits: u32, facing: f32) -> String {
    let dx = (bits & k::R != 0) as i32 - (bits & k::L != 0) as i32;
    let dy = (bits & k::D != 0) as i32 - (bits & k::U != 0) as i32;
    let rel = if facing >= 0.0 { dx } else { -dx };
    let digit = match (rel, dy) {
        (-1, -1) => 7,
        (0, -1) => 8,
        (1, -1) => 9,
        (-1, 0) => 4,
        (1, 0) => 6,
        (-1, 1) => 1,
        (0, 1) => 2,
        (1, 1) => 3,
        _ => 5,
    };
    let names = [
        (k::X, "LP"),
        (k::Y, "HP"),
        (k::Z, "MP"),
        (k::A, "LK"),
        (k::B, "HK"),
        (k::C, "MK"),
        (k::D2, "SP1"),
        (k::W, "SP2"),
        (k::E, "SP3"),
        (k::T, "AWAKE"),
        (k::S, "CHG"),
        (k::GUARD, "GRD"),
        (k::TAUNT, "TAUNT"),
    ];
    let buttons: Vec<&str> = names
        .iter()
        .filter(|(bit, _)| bits & bit != 0)
        .map(|(_, name)| *name)
        .collect();
    if buttons.is_empty() {
        digit.to_string()
    } else {
        format!("{digit}{}", buttons.join("+"))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameData {
    pub state: i32,
    pub anim: i32,
    pub startup: i32,
    pub active: i32,
    pub recovery: i32,
    pub total: i32,
}

pub fn analyze(frames: &[(i32, bool)]) -> (i32, i32, i32, i32) {
    let mut elapsed = 0;
    let mut first_active = None;
    let mut active = 0;
    let mut last_active_end = 0;
    for (time, has_hitbox) in frames {
        let dur = if *time < 0 { 1 } else { *time };
        if *has_hitbox {
            if first_active.is_none() {
                first_active = Some(elapsed + 1);
            }
            active += dur;
            last_active_end = elapsed + dur;
        }
        elapsed += dur;
    }
    let startup = first_active.unwrap_or(0);
    let recovery = if first_active.is_some() {
        (elapsed - last_active_end).max(0)
    } else {
        0
    };
    (startup, active, recovery, elapsed)
}

pub fn anim_frame_data(anim: &Animation) -> FrameData {
    let frames: Vec<(i32, bool)> = anim
        .frames
        .iter()
        .map(|frame| (frame.time, !frame.clsn1.is_empty()))
        .collect();
    let (startup, active, recovery, total) = analyze(&frames);
    FrameData {
        state: 0,
        anim: anim.id,
        startup,
        active,
        recovery,
        total,
    }
}

pub fn from_fighter(fighter: &Fighter) -> Option<FrameData> {
    if fighter.move_type != 'A' {
        return None;
    }
    let anim = fighter.anim_def.anims.get(&fighter.anim_real)?;
    Some(FrameData {
        state: fighter.state_no,
        anim: fighter.anim_real,
        ..anim_frame_data(anim)
    })
}

#[derive(Clone, Copy, Debug, Default)]
pub struct MoveTracker {
    pub last: Option<FrameData>,
    seen: (i32, i32),
}

impl MoveTracker {
    pub fn observe_data(&mut self, data: Option<FrameData>) {
        let Some(data) = data else {
            return;
        };
        if (data.state, data.anim) == self.seen {
            return;
        }
        self.seen = (data.state, data.anim);
        let keep = self
            .last
            .is_some_and(|last| last.state == data.state && last.active > 0 && data.active == 0);
        if !keep && (data.active > 0 || data.total > 0) {
            self.last = Some(data);
        }
    }
}

pub(super) fn draw<P: Fn(f32, f32) -> Vec2, T: Fn(&str, f32, f32, f32, Color, Align, bool)>(
    tracker: &MoveTracker,
    advantage: Option<i32>,
    p: &P,
    text: &T,
    s: f32,
    w: f32,
) {
    let (x, y, card_w, card_h) = (w - 152.0 - super::training_panel::EDGE, 76.0, 152.0, 48.0);
    crate::hud_card::draw(
        &crate::hud_card::Card {
            at: p(x, y),
            size: vec2(card_w, card_h) * s,
            accent: super::side_color(0),
            alpha: 0.95,
        },
        0.5 * s,
    );
    text(
        tr3("DADOS DO GOLPE", "FRAME DATA", "DATOS DEL GOLPE"),
        x + 6.0,
        y + 9.0,
        5.2,
        Color::new(1.0, 1.0, 1.0, 0.9),
        Align::Left,
        true,
    );
    let Some(data) = tracker.last else {
        text(
            tr3("use um golpe", "throw a move", "usa un golpe"),
            x + 6.0,
            y + 24.0,
            5.2,
            hex("#c3caf0"),
            Align::Left,
            false,
        );
        return;
    };
    text(
        &format!("state {} · anim {}", data.state, data.anim),
        x + card_w - 6.0,
        y + 9.0,
        4.6,
        hex("#c3caf0"),
        Align::Right,
        false,
    );
    let startup = if data.startup > 0 {
        data.startup.to_string()
    } else {
        "—".to_string()
    };
    text(
        &format!(
            "S {startup} · A {} · R {} · T {}",
            data.active, data.recovery, data.total
        ),
        x + 6.0,
        y + 24.0,
        6.2,
        hex("#ffcc33"),
        Align::Left,
        true,
    );
    let advantage_line = match advantage {
        Some(frames) if frames > 0 => {
            format!("{} +{frames}", tr3("vantagem", "advantage", "ventaja"))
        }
        Some(frames) => format!("{} {frames}", tr3("vantagem", "advantage", "ventaja")),
        None => tr3(
            "acerte ou seja defendido p/ vantagem",
            "hit or get blocked for advantage",
            "acierta o sé bloqueado p/ ventaja",
        )
        .to_string(),
    };
    text(
        &advantage_line,
        x + 6.0,
        y + 38.0,
        5.0,
        hex("#7dffb0"),
        Align::Left,
        false,
    );
}

#[cfg(test)]
mod tests;
