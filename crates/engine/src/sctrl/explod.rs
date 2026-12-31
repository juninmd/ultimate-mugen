use crate::chardef::Controller;
use crate::matchs::{cast_shadow, AnimCursor, Match};

pub fn modify_explod(m: &mut Match, i: usize, sc: &Controller) {
    let l = m.fighters[i].lscl;
    let id = if sc.has("id", 0) {
        m.num(i, sc, "id", -1.0, 0) as i32
    } else {
        -1
    };
    let me = m.fighters[i].id;
    let one = |k: &str| sc.has(k, 0).then(|| m.num(i, sc, k, 0.0, 0) as f32);
    let flag = |k: &str| one(k).map(|v| v != 0.0);
    let pair = |k: &str, d: f64, scale: f32| {
        sc.has(k, 0)
            .then(|| [0, 1].map(|c| m.num(i, sc, k, d, c) as f32 * scale))
    };
    let (vel, acc) = (
        pair("vel", 0.0, l).or_else(|| pair("velocity", 0.0, l)),
        pair("accel", 0.0, l),
    );
    let (pos, scale) = (pair("pos", 0.0, l), pair("scale", 1.0, 1.0));
    let (bind_time, remove_time, priority) =
        (one("bindtime"), one("removetime"), one("sprpriority"));
    let (on_top, under) = (flag("ontop"), flag("under"));
    let (on_get_hit, ignore_hit_pause, own_pal) = (
        flag("removeongethit"),
        flag("ignorehitpause"),
        flag("ownpal"),
    );
    let (facing, vfacing) = (one("facing"), one("vfacing"));
    let super_move = one("supermovetime").or_else(|| one("supermove"));
    let pause_move = one("pausemovetime").or_else(|| one("pausemove"));
    let (alpha, angle) = (one("alpha"), one("angle"));
    let trans = sc.raw("trans").map(|t| t.trim().to_ascii_lowercase());
    let shadow = sc.raw("shadow").map(|raw| cast_shadow(Some(raw)));
    let anim = sc.raw("anim").and_then(|raw| {
        let (no, own) = crate::value_ref::eval(m, i, raw, true);
        let def = if own {
            m.fighters[i].def.clone()
        } else {
            m.fx.clone()?
        };
        def.anims
            .contains_key(&(no as i32))
            .then(|| (def, no as i32))
    });
    let anchor = sc.raw("postype").map(|raw| {
        let [x, y] = pos.unwrap_or_default();
        m.explod_anchor(i, raw.trim().to_ascii_lowercase().as_str(), x, y, 1.0)
    });
    let owner_facing = m.fighters[i].facing;
    for e in m
        .explods
        .iter_mut()
        .filter(|e| e.owner == me && (id < 0 || e.id == id))
    {
        if let Some([x, y]) = vel {
            (e.vel.x, e.vel.y) = (x, y);
        }
        if let Some([x, y]) = acc {
            (e.accel.x, e.accel.y) = (x, y);
        }
        if let Some([x, y]) = pos {
            (e.bind_off.x, e.bind_off.y) = (x, y);
        }
        if let Some(a) = &anchor {
            (e.pos.x, e.pos.y) = (a.x, a.y);
            e.screen = a.bind_to.is_none();
            e.bind_to = a.bind_to;
        }
        if let Some((def, no)) = anim.as_ref().filter(|(_, no)| *no != e.cur.anim) {
            e.cur = AnimCursor::new(def.clone(), *no);
        }
        if let Some(v) = scale {
            e.scale = v;
        }
        if let Some(t) = remove_time {
            e.remove_time = t as i32;
        }
        if let Some(t) = bind_time {
            e.bind_time = t as i32;
        }
        if let Some(p) = priority {
            e.spr_priority = p as i32;
        }
        if let Some(v) = on_top {
            e.on_top = v;
        }
        if let Some(v) = under {
            e.under = v;
        }
        if let Some(v) = on_get_hit {
            e.remove_on_get_hit = v;
        }
        if let Some(v) = ignore_hit_pause {
            e.ignore_hit_pause = v;
        }
        if let Some(v) = own_pal {
            e.own_pal = v;
        }
        if let Some(v) = facing {
            e.facing = owner_facing * if v < 0.0 { -1.0 } else { 1.0 };
        }
        if let Some(v) = vfacing {
            e.vfacing = if v < 0.0 { -1.0 } else { 1.0 };
        }
        if let Some(v) = super_move {
            e.super_move = v as i32;
        }
        if let Some(v) = pause_move {
            e.pause_move = v as i32;
        }
        if let Some(v) = alpha {
            e.alpha = (v / 256.0).clamp(0.0, 1.0);
        }
        if let Some(v) = angle {
            e.angle = v;
        }
        if let Some(v) = shadow {
            e.shadow = v;
        }
        if let Some(t) = &trans {
            e.add = t.starts_with("add") && t != "addalpha";
        }
    }
}
