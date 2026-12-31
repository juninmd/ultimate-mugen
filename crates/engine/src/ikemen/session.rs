use crate::expr::{eval, Node};
use crate::matchs::Match;
use crate::triggers::Ctx;

pub fn trigger(c: &Ctx, name: &str, args: &[Node]) -> Option<f64> {
    let m = c.m;
    let f = &m.fighters[c.i];
    let arg = |i: usize| args.get(i).map(|n| eval(n, c)).unwrap_or(0.0);
    Some(match name {
        "stagetime" => m.round_time as f64,
        "ishost" => m.session.is_host as i32 as f64,
        "consecutivewins" => m.session.win_streak[f.side.min(1)] as f64,
        "lerp" => {
            let a = arg(0);
            a + (arg(1) - a) * arg(2).clamp(0.0, 1.0)
        }
        _ => return None,
    })
}

pub fn cmpstr(m: &Match, name: &str, value: &str) -> Option<bool> {
    match name {
        "gamemode" => Some(m.session.game_mode.eq_ignore_ascii_case(value)),
        _ => None,
    }
}
