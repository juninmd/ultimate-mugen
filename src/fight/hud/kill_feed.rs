use crate::gfx::*;
use crate::i18n::tr3;
use crate::ui::{alpha, Align, Ui, VW};
use ume_engine::fighter::Fighter;
use ume_engine::matchs::{Match, ENGINE_STATE_ARENA_EXIT};

const SHOW_TICKS: i64 = 300;
const FADE_TICKS: i64 = 45;
const MAX_LINES: usize = 5;
const RIGHT: f32 = VW - 14.0;
const TOP: f32 = 330.0;
const ROW: f32 = 34.0;
const SIZE: f32 = 19.0;
const PAD: f32 = 12.0;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Entry {
    pub victim: String,
    pub victim_color: [f32; 3],
    pub killer: Option<(String, [f32; 3])>,
    pub ring_out: bool,
    pub at: i64,
}

#[derive(Default)]
pub(crate) struct KillFeed {
    out: Vec<u32>,
    entries: Vec<Entry>,
    squad_ring_outs: u32,
}

fn is_out(f: &Fighter) -> bool {
    !f.alive || f.life <= 0.0 || f.state_no == ENGINE_STATE_ARENA_EXIT
}

fn tint(m: &Match, f: &Fighter) -> [f32; 3] {
    if m.arena_teams() > 2 {
        super::team_tint(f.faction)
    } else {
        super::side_tint(f.side)
    }
}

fn squad_hit(m: &Match, f: &Fighter) -> bool {
    f.last_hit_by
        .and_then(|id| m.fighters.iter().find(|k| k.id == id))
        .and_then(|k| m.fighters.iter().find(|r| r.id == k.root))
        .is_some_and(|r| r.side == 0)
}

fn entry(m: &Match, f: &Fighter) -> Entry {
    let killer = f
        .last_hit_by
        .and_then(|id| m.fighters.iter().find(|k| k.id == id))
        .and_then(|k| m.fighters.iter().find(|r| r.id == k.root))
        .filter(|r| r.id != f.id)
        .map(|r| (r.def.name.clone(), tint(m, r)));
    Entry {
        victim: f.def.name.clone(),
        victim_color: tint(m, f),
        killer,
        ring_out: f.state_no == ENGINE_STATE_ARENA_EXIT,
        at: m.game_time,
    }
}

impl KillFeed {
    pub(crate) fn observe(&mut self, m: &Match) {
        if !m.power_arena {
            self.out.clear();
            self.entries.clear();
            return;
        }
        for f in m.roots().filter(|f| !f.destroyed) {
            let (out, known) = (is_out(f), self.out.contains(&f.id));
            if out && !known {
                self.out.push(f.id);
                if m.round_state >= 2 {
                    let e = entry(m, f);
                    self.squad_ring_outs += u32::from(e.ring_out && f.side != 0 && squad_hit(m, f));
                    self.entries.push(e);
                }
            } else if !out && known {
                self.out.retain(|&id| id != f.id);
            }
        }
        let now = m.game_time;
        self.entries
            .retain(|e| (0..SHOW_TICKS).contains(&(now - e.at)));
        let extra = self.entries.len().saturating_sub(MAX_LINES);
        self.entries.drain(..extra);
    }

    pub(crate) fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub(crate) fn squad_ring_outs(&self) -> u32 {
        self.squad_ring_outs
    }
}

pub(crate) fn verb(entry: &Entry) -> &'static str {
    match (entry.killer.is_some(), entry.ring_out) {
        (true, true) => tr3("jogou para fora", "rang out", "sacó del ring a"),
        (true, false) => tr3("derrubou", "knocked out", "derribó a"),
        (false, true) => tr3("caiu da arena", "fell off the arena", "cayó de la arena"),
        (false, false) => tr3("está fora", "is out", "quedó fuera"),
    }
}

fn color(c: [f32; 3], a: f32) -> Color {
    Color::new(c[0], c[1], c[2], a)
}

fn draw_entry(ui: &Ui, e: &Entry, y: f32, a: f32, comic: bool) {
    let verb = verb(e);
    let color = |c: [f32; 3], a: f32| {
        if comic {
            crate::poly::with_a(crate::poly::shade(color(c, 1.0), 0.55), a)
        } else {
            color(c, a)
        }
    };
    let plain = if comic { crate::comic::INK } else { WHITE };
    let paper = if comic {
        alpha(crate::comic::CREAM, 0.88 * a)
    } else {
        Color::new(0.02, 0.03, 0.08, 0.72 * a)
    };
    let mut parts: Vec<(&str, Color)> = Vec::with_capacity(3);
    if let Some((name, c)) = &e.killer {
        parts.push((name, color(*c, a)));
        parts.push((verb, alpha(plain, 0.85 * a)));
        parts.push((&e.victim, color(e.victim_color, a)));
    } else {
        parts.push((&e.victim, color(e.victim_color, a)));
        parts.push((verb, alpha(plain, 0.85 * a)));
    }
    let gap = ui.measure(" ", SIZE, false).max(4.0);
    let width: f32 = parts
        .iter()
        .map(|(t, _)| ui.measure(t, SIZE, false))
        .sum::<f32>()
        + gap * (parts.len() - 1) as f32;
    let left = RIGHT - width - PAD * 2.0;
    ui.rect(left, y, width + PAD * 2.0, ROW - 4.0, paper);
    ui.rect(left, y, 4.0, ROW - 4.0, parts[0].1);
    if comic {
        ui.rect_lines(
            left,
            y,
            width + PAD * 2.0,
            ROW - 4.0,
            2.0,
            alpha(crate::comic::INK, a),
        );
    }
    let mut x = left + PAD;
    for (text, c) in parts {
        ui.text(text, x, y + ROW - 12.0, SIZE, c, Align::Left, false);
        x += ui.measure(text, SIZE, false) + gap;
    }
}

impl super::Hud {
    pub fn squad_ring_outs(&self) -> u32 {
        self.feed.squad_ring_outs()
    }

    pub fn draw_kill_feed(&mut self, ui: &Ui, m: &Match) {
        super::opacity::hud(|| {
            self.feed.observe(m);
            let now = m.game_time;
            for (row, e) in self.feed.entries().iter().enumerate() {
                let left = SHOW_TICKS - (now - e.at);
                let a = (left as f32 / FADE_TICKS as f32).clamp(0.0, 1.0);
                draw_entry(ui, e, TOP + row as f32 * ROW, a, self.comic.is_some());
            }
        });
    }
}

#[cfg(test)]
#[path = "kill_feed_tests.rs"]
mod tests;
