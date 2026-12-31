use super::placement;
use super::{flash_guard, DrawOpts, Gfx, MatchRenderer};
use crate::gfx::*;
use crate::ring3d::{Shown, View};
use crate::stages::Stage;
use crate::ui::Ui;
use crate::vfx::{FxParams, Vfx};
use ume_engine::chardef::Source;
use ume_engine::fighter::Fighter;
use ume_engine::flags::asf;
use ume_engine::matchs::{AnimCursor, Explod, Match, Projectile};
use ume_engine::ring3d::Drift;

const NEAR_A_FIGHTER: f32 = 40.0;
const BEHIND: f32 = -0.8;
const AHEAD: f32 = 0.55;
const TOPMOST: f32 = 3.0;
const BEAM: f32 = 130.0;
const FAR_AWAY: f32 = 60.0;
const SPARK_GAIN: f32 = 0.55;

enum What<'a> {
    Body(usize),
    Shot(&'a Projectile),
    Effect(&'a Explod),
}

struct Item<'a> {
    what: What<'a>,
    away: f32,
    rank: (i32, usize),
    card: Card,
}

struct Anchor {
    x: f32,
    drift: Drift,
    away: f32,
    priority: i32,
}

struct Cast {
    anchors: Vec<Anchor>,
}

impl Cast {
    fn new(view: &View, m: &Match) -> Cast {
        let of = |f: &Fighter| Anchor {
            x: f.pos.x,
            drift: f.drift,
            away: view.away(f.pos.x, 0.0),
            priority: f.spr_priority,
        };
        Cast {
            anchors: m.roots().filter(|f| !f.destroyed).map(of).collect(),
        }
    }

    fn place(&self, view: &View, x: f32, drift: Drift, priority: i32) -> (f32, f32) {
        let side = if drift.loose { drift.side } else { 0.0 };
        let gap = |a: &Anchor| (a.x - x).hypot(a.drift.side - side);
        match self
            .anchors
            .iter()
            .min_by(|a, b| gap(a).total_cmp(&gap(b)))
            .filter(|a| gap(a) < NEAR_A_FIGHTER)
        {
            Some(a) => (a.away, if priority < a.priority { BEHIND } else { AHEAD }),
            None => (view.away(x, side), 0.0),
        }
    }
}

fn wide(cur: &AnimCursor, scale: [f32; 2], lscl: f32) -> bool {
    let Some(fr) = cur.frame() else { return false };
    let Some(spr) = cur.def.sprites.get(&(fr.group, fr.index)) else {
        return false;
    };
    let k = spr.scale * lscl;
    let (w, h) = (
        (spr.width * k * scale[0] * fr.xscale).abs(),
        (spr.height * k * scale[1] * fr.yscale).abs(),
    );
    w > BEAM && w > h * 2.0
}

fn backdrop_effect(m: &Match, e: &Explod) -> bool {
    e.under || !e.on_top && m.roots().all(|f| e.spr_priority < f.spr_priority)
}

fn draw_shot(g: &mut Gfx, m: &Match, p: &Projectile) {
    let Some(fr) = p.cur.frame() else { return };
    let o = DrawOpts {
        explod: placement::own_size(&p.cur.def),
        ..Default::default()
    };
    MatchRenderer::draw_sprite(
        g, m, &p.cur.def, fr, p.pos.x, p.pos.y, p.facing, p.lscl, p.scale, &o, 0.0, 0.0,
    );
}

fn draw_effect(g: &mut Gfx, m: &Match, e: &Explod) {
    let Some(fr) = e.cur.frame() else { return };
    let owner = m.idx(e.owner);
    let at = e.world_pos(m.camera);
    let o = DrawOpts {
        add: e.add,
        vflip: e.vfacing < 0.0,
        explod: e.cur.def.source == Source::Mugen,
        remap: owner.map_or(&[], |i| m.fighters[i].remap.as_slice()),
        pal: owner.filter(|_| !e.own_pal).map(|i| m.fighter_pal(i)),
        alpha: e.alpha,
        angle: e.angle,
        ..Default::default()
    };
    MatchRenderer::draw_sprite(
        g, m, &e.cur.def, fr, at.x, at.y, e.facing, e.lscl, e.scale, &o, 0.0, 0.0,
    );
}

impl MatchRenderer {
    fn ring_items<'a>(&mut self, view: &View, m: &'a Match) -> Vec<Item<'a>> {
        let cast = Cast::new(view, m);
        let pivot = |x: f32| [Self::sx(m, x), Self::sy(m, 0.0)];
        let mut items: Vec<Item> = Vec::new();
        for (i, f) in m.fighters.iter().enumerate() {
            let modelled = crate::model3d::is_3d(&f.def.id) && !f.is_helper;
            if f.destroyed || modelled || self.flash_guard.takes_helper(m, i) {
                continue;
            }
            let (away, mut nearer) = if f.is_helper {
                cast.place(view, f.pos.x, f.drift, f.spr_priority)
            } else {
                (view.away(f.pos.x, 0.0), 0.0)
            };
            if f.has_assert(asf::DRAWUNDER) {
                nearer = BEHIND;
            }
            let along = f.is_helper
                && !f.helper_player
                && f.sprite_frame().is_some_and(|fr| {
                    let spr = f.sprite_def().sprites.get(&(fr.group, fr.index));
                    spr.is_some_and(|spr| {
                        spr.width * spr.scale * f.sprite_scale()[0].abs() > BEAM
                            && spr.width > spr.height * 2.0
                    })
                });
            items.push(Item {
                what: What::Body(i),
                away: away - nearer,
                rank: (f.spr_priority, items.len()),
                card: view.stand(pivot(f.pos.x), f.pos.x, f.drift, along, nearer),
            });
        }
        for p in &m.projectiles {
            if self.flash_guard.takes_projectile(m, p) {
                continue;
            }
            let (away, nearer) = cast.place(view, p.pos.x, p.drift, p.spr_priority);
            let card = view.stand(
                pivot(p.pos.x),
                p.pos.x,
                p.drift,
                wide(&p.cur, p.scale, p.lscl),
                nearer,
            );
            items.push(Item {
                what: What::Shot(p),
                away: away - nearer,
                rank: (p.spr_priority, items.len()),
                card,
            });
        }
        for e in m.explods.iter().filter(|e| !e.screen) {
            if self.flash_guard.takes_explod(m, e) {
                continue;
            }
            let (away, mut nearer) = cast.place(view, e.pos.x, e.drift, e.spr_priority);
            if e.under {
                nearer = BEHIND;
            } else if e.on_top {
                nearer = TOPMOST;
            }
            let card = view.stand(
                pivot(e.pos.x),
                e.pos.x,
                e.drift,
                wide(&e.cur, e.scale, e.lscl),
                nearer,
            );
            items.push(Item {
                what: What::Effect(e),
                away: away - nearer,
                rank: (e.spr_priority, items.len()),
                card,
            });
        }
        items.sort_by(|a, b| b.away.total_cmp(&a.away).then(a.rank.cmp(&b.rank)));
        items
    }

    fn screen_effects(&mut self, g: &mut Gfx, m: &Match, behind: bool) {
        for e in m
            .explods
            .iter()
            .filter(|e| e.screen && backdrop_effect(m, e) == behind)
        {
            if !self.flash_guard.takes_explod(m, e) {
                draw_effect(g, m, e);
            }
        }
    }

    pub(super) fn draw_ring(
        &mut self,
        g: &mut Gfx,
        m: &Match,
        stage: &Stage,
        vfx: &mut Vfx,
        ui: &Ui,
    ) -> FxParams {
        g.fit(m.view_w, m.view_h);
        clear_background(BLACK);
        let calm = crate::tweaks::current().reduce_motion;
        let gain = g.fx_gain;
        let motion = if calm { 0.0 } else { gain };
        let (mut shx, mut shy) = vfx.shake(motion);
        if m.shake_time > 0 && !calm {
            if m.shake_vertical() {
                shy += m.shake_offset();
            } else {
                shx += m.shake_offset();
            }
        }
        let flat = (g.view_scale, g.ox, g.oy);
        let hero = usize::from(
            m.roots()
                .find(|f| self.human.contains(&f.id))
                .is_some_and(|f| f.side == 1),
        );
        let shown = Shown {
            shake: [shx * flat.0, shy * flat.0],
            hero,
            calm,
        };
        self.squash = (0..m.fighters.len())
            .map(|i| {
                if gain > 0.0 {
                    vfx.squash_scale(i)
                } else {
                    [1.0; 2]
                }
            })
            .collect();
        self.fx.begin_frame(m, gain);
        crate::stagelook::select(stage.kind);
        g.ring = self.ring.open(m, &shown);
        let Some(view) = g.ring.take() else {
            return vfx.params(0.0, (0.5, 0.5), 0.0);
        };
        self.flash_guard.begin(m.game_time, motion);
        self.flash_guard.offer_env_color(m);
        let items = self.ring_items(&view, m);
        let farthest = m
            .roots()
            .filter(|f| !f.destroyed)
            .map(|f| view.away(f.pos.x, 0.0))
            .fold(0.0, f32::max);
        let focus = m
            .roots()
            .filter(|f| f.alive)
            .map(|f| f.pos.x)
            .fold((0.0, 0.0), |(sum, n), x| (sum + x, n + 1.0));
        let focus = focus.0 / f32::max(focus.1, 1.0);
        let (scale, line) = (
            view.pixel_scale(focus),
            view.fight_line([Self::sx(m, focus), Self::sy(m, 0.0)], focus),
        );
        let (distant, close) = (view.backdrop(FAR_AWAY), view.backdrop(farthest + 1.2));
        g.ring = Some(view);
        let whole = Rect::new(0.0, 0.0, screen_width(), screen_height());
        set_card(Some(distant));
        self.flash_guard.draw(whole, true);
        self.screen_effects(g, m, true);
        (g.view_scale, g.ox, g.oy) = (scale, 0.0, 0.0);
        g.fx_gain = gain * SPARK_GAIN;
        if gain > 0.0 {
            set_card(Some(close));
            vfx.draw_back(g, m, 0.0, 0.0);
        }
        g.view_scale = 1.0;
        for item in items {
            set_card(Some(item.card));
            match item.what {
                What::Body(i) => self.draw_fighter(g, m, &m.fighters[i], i, 0.0, 0.0),
                What::Shot(p) => draw_shot(g, m, p),
                What::Effect(e) => draw_effect(g, m, e),
            }
        }
        if self.debug {
            set_card(Some(line));
            let ring = g.ring.take();
            self.draw_debug(g, m);
            g.ring = ring;
        }
        set_card(None);
        (g.view_scale, g.ox, g.oy) = flat;
        self.screen_effects(g, m, false);
        self.flash_guard.draw(whole, false);
        g.view_scale = scale;
        if gain > 0.0 {
            vfx.draw_world(g, m, 0.0, 0.0, ui);
        }
        let eyes = g.world(m, 0.0, 0.0)(focus, -45.0);
        (g.view_scale, g.ox, g.oy) = flat;
        g.fx_gain = gain;
        g.ring = None;
        if gain > 0.0 {
            vfx.draw_lines((eyes.x, eyes.y), gain);
        }
        if let Some((t, c)) = m
            .flash
            .filter(|(_, c)| gain > 0.2 && !flash_guard::is_guarded_env_color(*c))
        {
            let [r, gr, b, _] = c.map(|v| v / 255.0);
            draw_rectangle(
                0.0,
                0.0,
                whole.w,
                whole.h,
                Color::new(r, gr, b, (t as f32 / 10.0).min(0.85)),
            );
        }
        vfx.params(gain.max(0.0), (eyes.x / whole.w, eyes.y / whole.h), 0.35)
    }
}
