use super::*;
use crate::i18n::tr3;
use crate::match_stats::{clock_text, snapshot};
use std::cell::{Cell, RefCell};
const FILE: &str = "results-best.txt";
const MAX_ROWS: usize = 64;
const KEY_MAX: usize = 96;
const RIBBON: (f32, f32, f32, f32) = (620.0, 208.0, 400.0, 32.0);
const PILL: (f32, f32, f32, f32) = (790.0, 210.0, 230.0, 28.0);
const RANK_TILE: (f32, f32, f32, f32) = (1034.0, 212.0, 72.0, 72.0);
const GOLD: &str = "#ffcc33";
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Best {
    pub(super) rank: u8,
    pub(super) combo: i32,
    pub(super) ticks: i64,
}
thread_local! {
    static CACHE: RefCell<Option<Vec<(String, Best)>>> = const { RefCell::new(None) };
    static LAST: Cell<Option<(Best, bool)>> = const { Cell::new(None) };
    static HOLD: Cell<u32> = const { Cell::new(0) };
}

pub(super) fn rank_score(rank: &str) -> u8 {
    match rank {
        "S" => 3,
        "A" => 2,
        "B" => 1,
        _ => 0,
    }
}

fn rank_letter(score: u8) -> &'static str {
    match score {
        3 => "S",
        2 => "A",
        1 => "B",
        _ => "C",
    }
}

pub(super) fn better(candidate: Best, previous: Option<Best>) -> bool {
    if candidate.ticks <= 0 {
        return false;
    }
    let Some(prev) = previous else {
        return true;
    };
    if candidate.rank != prev.rank {
        return candidate.rank > prev.rank;
    }
    if candidate.combo != prev.combo {
        return candidate.combo > prev.combo;
    }
    candidate.ticks < prev.ticks
}

pub(super) fn key(mode: &str, fighter: &str) -> String {
    format!("{mode}:{fighter}")
        .replace('|', "_")
        .chars()
        .take(KEY_MAX)
        .collect()
}

pub(super) fn format_line(key: &str, best: Best) -> String {
    format!(
        "{key}|{}|{}|{}",
        rank_letter(best.rank),
        best.combo,
        best.ticks
    )
}

pub(super) fn parse(text: &str) -> Vec<(String, Best)> {
    let mut rows = Vec::new();
    for line in text.lines() {
        if rows.len() >= MAX_ROWS {
            break;
        }
        let line = line.trim_end_matches('\r');
        let mut parts = line.split('|');
        let (Some(key), Some(rank), Some(combo), Some(ticks), None) = (
            parts.next(),
            parts.next(),
            parts.next(),
            parts.next(),
            parts.next(),
        ) else {
            continue;
        };
        if key.is_empty() || key.chars().count() > KEY_MAX {
            continue;
        }
        let rank = match rank {
            "S" | "A" | "B" | "C" => rank_score(rank),
            _ => continue,
        };
        let Ok(combo) = combo.parse::<i32>() else {
            continue;
        };
        let Ok(ticks) = ticks.parse::<i64>() else {
            continue;
        };
        if combo < 0 || ticks <= 0 {
            continue;
        }
        rows.push((key.to_string(), Best { rank, combo, ticks }));
    }
    rows
}

fn load_rows() -> Vec<(String, Best)> {
    CACHE.with(|cache| {
        if let Some(rows) = cache.borrow().as_ref() {
            return rows.clone();
        }
        let rows = parse(&crate::storage::read(FILE).unwrap_or_default());
        *cache.borrow_mut() = Some(rows.clone());
        rows
    })
}

fn store_rows(rows: &[(String, Best)]) {
    let text = rows
        .iter()
        .map(|(key, best)| format_line(key, *best))
        .collect::<Vec<_>>()
        .join("\n");
    crate::storage::write(FILE, &text);
    CACHE.with(|cache| *cache.borrow_mut() = Some(rows.to_vec()));
}

fn life_pct(sess: &crate::session::Session, side: usize) -> i32 {
    let (life, max) = sess
        .m
        .roots()
        .filter(|f| f.side == side)
        .fold((0.0f32, 0.0f32), |a, f| {
            (a.0 + f.life.max(0.0), a.1 + f.life_max)
        });
    if max > 0.0 {
        (life / max * 100.0).round() as i32
    } else {
        0
    }
}

impl App {
    pub(super) fn results_record_settle(&mut self, winner: usize) {
        if self.mode == Mode::Training || self.replaying.is_some() {
            LAST.with(|last| last.set(None));
            return;
        }
        let Some(sess) = self.session.as_ref() else {
            LAST.with(|last| last.set(None));
            return;
        };
        let stats = snapshot();
        let side = if life_pct(sess, 0) >= life_pct(sess, 1) {
            0
        } else {
            1
        };
        let (rank, _) = super::results_stats::performance_rank(
            life_pct(sess, side),
            stats.best_combo[side],
            stats.ticks,
        );
        let candidate = Best {
            rank: rank_score(rank),
            combo: stats.best_combo[side],
            ticks: stats.ticks,
        };
        let fighter = if winner == 0 { self.sel.0 } else { self.sel.1 };
        let row_key = key(self.mode.key(), &self.reg.chars[fighter].id);
        let mut rows = load_rows();
        let previous = rows.iter().find(|(k, _)| *k == row_key).map(|(_, b)| *b);
        let is_new = better(candidate, previous);
        if !is_new {
            let held = LAST
                .with(Cell::get)
                .is_some_and(|(b, new)| new && b == candidate);
            let left = HOLD.with(Cell::get);
            if held && left > 0 {
                HOLD.with(|h| h.set(left - 1));
                return;
            }
            let best = previous.unwrap_or(candidate);
            LAST.with(|last| last.set(Some((best, false))));
            return;
        }
        if let Some((_, best)) = rows.iter_mut().find(|(k, _)| *k == row_key) {
            *best = candidate;
        } else {
            if rows.len() >= MAX_ROWS {
                rows.remove(0);
            }
            rows.push((row_key, candidate));
        }
        store_rows(&rows);
        HOLD.with(|h| h.set(40));
        LAST.with(|last| last.set(Some((candidate, true))));
    }
}

mod draw;

#[cfg(test)]
mod tests;
