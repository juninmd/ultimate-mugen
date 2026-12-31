use super::{Event, Match};
use crate::chardef::Box4;
use crate::fighter::asf;

pub const GUARD_THREAT_MARGIN: f32 = 30.0;

fn fold_bounds(boxes: &[Box4], sx: f32, sy: f32, flip: bool, px: f32, py: f32) -> Option<Box4> {
    let mut acc: Option<Box4> = None;
    for b in boxes {
        let (mut x1, mut x2) = (b[0] * sx, b[2] * sx);
        if flip {
            std::mem::swap(&mut x1, &mut x2);
            x1 = -x1;
            x2 = -x2;
        }
        let r = [px + x1, py + b[1] * sy, px + x2, py + b[3] * sy];
        acc = Some(match acc {
            Some(a) => [
                a[0].min(r[0]),
                a[1].min(r[1]),
                a[2].max(r[2]),
                a[3].max(r[3]),
            ],
            None => r,
        });
    }
    acc
}

fn fighter_bounds(f: &crate::fighter::Fighter, kind: u8) -> Option<Box4> {
    let fr = f.frame()?;
    let list = if kind == 1 { &fr.clsn1 } else { &fr.clsn2 };
    let modified;
    let list: &[Box4] = if f.clsn_mods.iter().any(|c| c.kind == kind) {
        modified = crate::sctrl::clsn::apply(&f.clsn_mods, kind, list);
        &modified
    } else {
        list
    };
    if list.is_empty() {
        return if kind == 2 {
            f.height_override.map(|(top, bottom)| {
                let (a, b) = (
                    f.pos.x - f.back_width() * f.facing,
                    f.pos.x + f.front_width() * f.facing,
                );
                [a.min(b), f.pos.y - top, a.max(b), f.pos.y + bottom]
            })
        } else {
            None
        };
    }
    let s = f.lscl * f.draw_scale[0];
    let (xscale, yscale) = if f.size_overrides.is_empty() {
        (f.def.scale_x, f.def.scale_y)
    } else {
        (f.c("size.xscale", 1.0), f.c("size.yscale", 1.0))
    };
    fold_bounds(
        list,
        xscale * s,
        yscale * f.lscl * f.draw_scale[1],
        fr.flip_h != (f.facing < 0.0),
        f.pos.x,
        f.pos.y,
    )
}

fn proj_bounds(p: &super::Projectile, kind: u8) -> Option<Box4> {
    let fr = p.cur.frame()?;
    let list = if kind == 1 { &fr.clsn1 } else { &fr.clsn2 };
    fold_bounds(
        list,
        p.lscl * p.scale[0],
        p.lscl * p.scale[1],
        p.facing < 0.0,
        p.pos.x,
        p.pos.y,
    )
}

fn gap(a0: f32, a1: f32, b0: f32, b1: f32) -> f32 {
    (a0.max(b0) - a1.min(b1)).max(0.0)
}

fn box_reaches(a: Option<Box4>, d: Option<Box4>, margin: f32) -> bool {
    let (Some(a), Some(d)) = (a, d) else {
        return false;
    };
    gap(a[0], a[2], d[0], d[2]) <= margin && gap(a[1], a[3], d[1], d[3]) <= margin
}

impl Match {
    pub(crate) fn guards_by_button(&self, i: usize) -> bool {
        (self.swarm.is_some() || self.lanes.active) && self.fighters[i].piloted
    }

    pub(crate) fn wants_guard(&self, i: usize, back: bool) -> bool {
        let f = &self.fighters[i];
        let back = back && (!self.guards_by_button(i) || f.cmd.active.contains("holddown"));
        back || f.guard_button || f.has_assert(asf::AUTOGUARD)
    }

    pub(super) fn holds_button_guard(&self, i: usize) -> bool {
        let f = &self.fighters[i];
        f.guard_button && (120..=155).contains(&f.state_no) && self.guards_by_button(i)
    }

    pub fn in_guard_threat(&self, i: usize) -> bool {
        if self.awaits_cut(i) {
            return true;
        }
        let me = &self.fighters[i];
        let margin = GUARD_THREAT_MARGIN * me.lscl;
        let mut body: Option<Option<Box4>> = None;
        let body_bounds =
            |cache: &mut Option<Option<Box4>>| *cache.get_or_insert_with(|| fighter_bounds(me, 2));
        for (enemy, e) in self.fighters.iter().enumerate() {
            if e.faction == me.faction
                || e.destroyed
                || !e.alive
                || e.ikemen.standby
                || e.has_assert(asf::UNGUARDABLE)
                || !self.same_lane(i, enemy)
            {
                continue;
            }
            if e.move_type != 'A' || !e.hitdef_active {
                continue;
            }
            let Some(h) = &e.hitdef else { continue };
            if h.guardflag.is_empty() || (e.pos.x - me.pos.x).abs() > h.guard_dist * e.lscl {
                continue;
            }
            let Some(d) = body_bounds(&mut body) else {
                return false;
            };
            if box_reaches(fighter_bounds(e, 1), Some(d), margin) {
                return true;
            }
        }
        for p in &self.projectiles {
            if p.faction == me.faction
                || p.dying
                || p.hitdef.guardflag.is_empty()
                || (p.pos.x - me.pos.x).abs() > p.guard_dist
            {
                continue;
            }
            let Some(d) = body_bounds(&mut body) else {
                return false;
            };
            if box_reaches(proj_bounds(p, 1), Some(d), margin) {
                return true;
            }
        }
        false
    }
}

pub const GUARD_TIME_DIVISOR: i32 = 3;
pub const PERFECT_GUARD_HEAL_RATIO: f32 = 0.015;
pub const PERFECT_GUARD_METER: f32 = 120.0;
pub const PERFECT_GUARD_PUSHBACK_SCALE: f32 = 0.65;

pub(super) fn scaled_ticks(ticks: i32) -> i32 {
    if ticks <= 0 {
        ticks
    } else {
        ((ticks + 1) / GUARD_TIME_DIVISOR).max(1)
    }
}

pub(super) fn guard_hit_time(base: i32, perfect: bool) -> i32 {
    let reduced = scaled_ticks(base);
    if perfect && reduced > 0 {
        (reduced * 2 / 3).max(1)
    } else {
        reduced
    }
}

pub(super) fn apply_perfect_guard_reward(m: &mut Match, d: usize) {
    if m.fighters[d].rush.perfect != crate::rush::PERFECT_FLASH {
        return;
    }
    let (fighter, side, healed) = {
        let fd = &mut m.fighters[d];
        let before = fd.life;
        let heal_amt = (fd.life_max * PERFECT_GUARD_HEAL_RATIO).round();
        fd.life = (fd.life + heal_amt).min(fd.life_max);
        fd.ghv.xvel *= PERFECT_GUARD_PUSHBACK_SCALE;
        (fd.id, fd.side, (fd.life - before).max(0.0))
    };
    m.add_power(d, PERFECT_GUARD_METER);
    m.tally.perfect_guard(side);
    m.events.push(Event::PerfectGuard {
        fighter,
        side,
        healed,
        meter: PERFECT_GUARD_METER,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positive_guard_timings_shrink_threefold_with_a_one_tick_floor() {
        assert_eq!(scaled_ticks(0), 0);
        assert_eq!(scaled_ticks(-1), -1);
        assert_eq!(scaled_ticks(1), 1);
        assert_eq!(scaled_ticks(7), 2);
        assert_eq!(scaled_ticks(9), 3);
        assert_eq!(scaled_ticks(12), 4);
        assert_eq!(scaled_ticks(16), 5);
        assert_eq!(scaled_ticks(20), 7);
    }

    #[test]
    fn perfect_guard_trims_the_reduced_stun_further() {
        assert_eq!(guard_hit_time(12, false), 4);
        assert_eq!(guard_hit_time(12, true), 2);
        assert_eq!(guard_hit_time(20, false), 7);
        assert_eq!(guard_hit_time(20, true), 4);
        assert_eq!(guard_hit_time(0, true), 0);
    }
}
