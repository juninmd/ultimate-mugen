use crate::gfx::*;
use crate::ui::Ui;
use ume_engine::matchs::{AnnounceKind, Match};

pub(super) fn announce_key(kind: AnnounceKind, total: i32, text: &str) -> u64 {
    let mut h: u64 = (total as u64) ^ ((kind as u8 as u64) << 32);
    for (i, b) in text.bytes().take(24).enumerate() {
        h ^= (b as u64) << ((i % 8) * 8);
    }
    h
}

pub(super) fn winner_side(m: &Match) -> Option<usize> {
    if m.winner_side >= 0 {
        return Some(m.winner_side as usize);
    }
    let (a, b) = (
        m.roots().any(|f| f.side == 0 && f.alive),
        m.roots().any(|f| f.side == 1 && f.alive),
    );
    match (a, b) {
        (true, false) => Some(0),
        (false, true) => Some(1),
        _ => None,
    }
}

pub(super) fn side_life_pct(m: &Match, side: usize) -> f32 {
    let (mut life, mut max) = (0.0f32, 0.0f32);
    for f in m.roots().filter(|f| f.side == side) {
        life += f.life;
        max += f.life_max;
    }
    if max <= 0.0 {
        1.0
    } else {
        (life / max).clamp(0.0, 1.0)
    }
}

pub(super) fn side_received_damage(m: &Match, side: usize) -> f32 {
    m.roots()
        .filter(|f| f.side == side)
        .map(|f| f.received_damage)
        .fold(0.0, f32::max)
}

pub(super) fn fit(ui: &Ui, text: &str, size: f32, max_px: f32, s: f32) -> f32 {
    let w = measure_text(text, Some(&ui.display), (size * s).max(9.0) as u16, 1.0).width;
    if w <= max_px || w <= 0.0 {
        size
    } else {
        (size * max_px / w).max(size * 0.62)
    }
}
