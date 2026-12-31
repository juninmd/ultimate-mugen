//! In-fight HUD drawn in game-view units (426.67 x 240) using the renderer's transform.
use crate::gfx::*;
use crate::poly;
use crate::render::Gfx;
use crate::session::TeamInfo;
use crate::ui::{hex, Align, Ui};
use ume_engine::fighter::Fighter;
use ume_engine::flags::{asf, gsf};
mod form_wheel;
use ume_engine::matchs::{Match, BASE_H, BASE_W};

mod alert_plate;
mod elements;
mod ghost;
pub use ghost::GhostHud;
mod advantage;
mod advantage_draw;
mod announce;
mod announce_text;
mod callout;
mod combo_tier;
mod comic;
mod danger;
mod face;
mod face_off;
mod face_off_box;
mod form_label;
mod ordeal_alert;
mod round_pips;
mod side_panel;
mod slant;
mod team_info;
pub(crate) use team_info::crowds_center;
mod beam_clash;
mod boss_bar;
mod debug_bars;
pub mod debug_panel;
mod debug_tabs;
mod dialogue_art;
mod energy;
mod energy_art;
mod form_status;
mod form_steps;
mod guard;
mod kill_feed;
mod life_art;
mod life_bar;
mod life_paint;
pub(crate) mod opacity;
mod palette;
mod passive_art;
mod passive_meter;
mod portrait_thumb;
mod rush_marker;
mod story_hud;
mod timer_ring;
pub(crate) mod training_data;
mod training_panel;
mod training_stats;
mod training_stats_panel;
pub(crate) use comic::{speech, Heads};
use palette::{poly_pt, side_color};
pub(crate) use palette::{side_tint, team_tint};

pub struct Hud {
    pub replay: bool,
    pub ghost: Option<GhostHud>,
    pub hidden: bool,
    pub paused: bool,
    pub inputs: Vec<(u32, u16)>,
    pub show_inputs: bool,
    pub training_speed_label: &'static str,
    life: life_bar::LifeFx,
    combo: [(i32, f32, i32, f32); 2],
    pop: [f32; 2],
    last_hits: [i32; 2],
    pub bars: Option<[Option<(f32, f32)>; 2]>,
    energy: energy::EnergyFx,
    pub advantage: advantage::AdvantageTracker,
    training: training_data::MoveTracker,
    training_stats: training_stats::TrainingStats,
    feed: kill_feed::KillFeed,
    pub comic: Option<comic::Heads>,
    pub heads: comic::Heads,
    picture: comic::Picture,
}

impl Hud {
    pub fn new() -> Self {
        Hud {
            replay: false,
            ghost: None,
            hidden: false,
            paused: false,
            inputs: vec![],
            show_inputs: true,
            training_speed_label: "100%",
            life: Default::default(),
            combo: [(0, 0.0, 0, 0.0); 2],
            pop: [0.0; 2],
            last_hits: [0; 2],
            bars: None,
            energy: Default::default(),
            advantage: advantage::AdvantageTracker::new(),
            training: Default::default(),
            training_stats: Default::default(),
            feed: Default::default(),
            comic: None,
            heads: [None; 2],
            picture: Default::default(),
        }
    }

    pub fn inject_last_combo(&mut self, hits: i32, dmg: f32) {
        self.combo[0] = (hits, dmg, 0, 0.0);
        self.training_stats.observe(hits, dmg, false);
    }

    pub fn inject_training_combo(&mut self, hits: i32, dmg: f32, live: bool) {
        self.training_stats.observe(hits, dmg, live);
        if live {
            self.combo[0] = (hits, dmg, 70, 0.0);
            self.last_hits[0] = hits;
        }
    }

    pub fn reset_training_stats(&mut self) {
        self.training_stats.reset();
        self.combo[0] = (0, 0.0, 0, 0.0);
        self.last_hits[0] = 0;
    }

    pub fn draw(
        &mut self,
        ui: &Ui,
        g: &mut Gfx,
        m: &Match,
        gt: f32,
        team: Option<&TeamInfo>,
        human: &[u32],
        cpu: &[u32],
        dummy: Option<crate::session::dummy::DummyPlan>,
        training_infinite: bool,
    ) {
        opacity::hud(|| self.draw_inner(ui, g, m, gt, team, human, cpu, dummy, training_infinite));
    }

    fn draw_inner(
        &mut self,
        ui: &Ui,
        g: &mut Gfx,
        m: &Match,
        gt: f32,
        team: Option<&TeamInfo>,
        human: &[u32],
        cpu: &[u32],
        dummy: Option<crate::session::dummy::DummyPlan>,
        training_infinite: bool,
    ) {
        // team leaders (first fighter of each side); partners get compact bars
        // Main bar per side: the fighter you control (side 0) / the front-line fighter still standing (side 1); everyone else gets a portrait tile.
        let main_of = |sd: usize| -> Option<&Fighter> {
            let mut first = None;
            let mut alive_fallback = None;
            for f in m.roots().filter(|f| f.side == sd) {
                if m.team_tag && !f.ikemen.standby {
                    return Some(f);
                }
                if human.contains(&f.id) && f.alive {
                    return Some(f);
                }
                if f.alive && alive_fallback.is_none() {
                    alive_fallback = Some(f);
                }
                if first.is_none() {
                    first = Some(f);
                }
            }
            alive_fallback.or(first)
        };
        let Some(r0) = main_of(0) else {
            return;
        };
        let Some(r1) = main_of(1).or(m.lanes.active.then_some(r0)) else {
            return;
        };
        // the world may be zoomed out (big teams) — the HUD always lays out on the base 426×240 view
        g.fit(
            BASE_W / crate::tweaks::current().hud_scale,
            BASE_H / crate::tweaks::current().hud_scale,
        );
        let s = g.view_scale;
        let (gox, goy) = (g.ox, g.oy);
        let p = |x: f32, y: f32| vec2(gox + x * s, goy + y * s);
        let roots = [r0, r1];
        let partners: Vec<&Fighter> = if m.fighters.len() > 2 {
            m.roots()
                .filter(|f| {
                    f.id != r0.id
                        && f.id != r1.id
                        && !(m.lanes.active && f.side == 1)
                        && !((m.swarm.is_some() || m.holds_court()) && f.side == 1)
                })
                .collect()
        } else {
            Vec::new()
        };
        let w = BASE_W;
        if m.lanes.active {
            if m.lanes.show_foe_hud {
                story_hud::draw_boss_bar(ui, g, r1);
            } else {
                story_hud::draw_target_bar(ui, g, m);
            }
        }
        let text = |t: &str, x: f32, y: f32, size: f32, c: Color, al: Align, disp: bool| {
            let font = if disp { &ui.display } else { &ui.body };
            let fs = (size * s).max(9.0) as u16;
            let d = measure_text(t, Some(font), fs, 1.0);
            let px = match al {
                Align::Left => p(x, y).x,
                Align::Center => p(x, y).x - d.width / 2.0,
                Align::Right => p(x, y).x - d.width,
            };
            draw_text_ex(
                t,
                px,
                p(x, y).y,
                TextParams {
                    font: Some(font),
                    font_size: fs,
                    color: c,
                    ..Default::default()
                },
            );
        };
        let outlined = |t: &str, x: f32, y: f32, size: f32, c: Color, al: Align| {
            let o = size * 0.07;
            for (dx, dy) in [(-o, 0.0), (o, 0.0), (0.0, -o), (0.0, o), (o, o * 1.5)] {
                text(
                    t,
                    x + dx,
                    y + dy,
                    size,
                    Color::new(0.07, 0.02, 0.12, c.a),
                    al,
                    true,
                );
            }
            text(t, x, y, size, c, al, true);
        };
        beam_clash::draw(&p, &outlined, s, gt, m);
        for it in &m.texts {
            let al = match it.align {
                0 => Align::Center,
                a if a < 0 => Align::Right,
                _ => Align::Left,
            };
            let c = Color::from_rgba(it.color[0], it.color[1], it.color[2], 255);
            for (k, line) in it.text.lines().enumerate() {
                text(
                    line,
                    it.pos.x,
                    it.pos.y + k as f32 * 9.0 * it.scale[1],
                    8.0 * it.scale[1],
                    c,
                    al,
                    false,
                );
            }
        }
        let hide_bars = m.global_asserts & gsf::NOBARDISPLAY != 0;
        let show_timer = !hide_bars && m.global_asserts & gsf::NOTIMEDISPLAY == 0;
        let hide_combo = roots.iter().any(|f| f.has_assert(asf::NOCOMBODISPLAY));
        if roots.len() >= 2 && !hide_bars {
            side_panel::scrim(&p);
            let pen = side_panel::Pen {
                ui,
                p: &p,
                text: &text,
                outlined: &outlined,
                s,
                gt,
            };
            for (side, fighter) in
                roots
                    .into_iter()
                    .enumerate()
                    .take(if m.lanes.active { 1 } else { 2 })
            {
                let seat = side_panel::Seat {
                    side,
                    fighter,
                    tag: side_tag(fighter.id, side, human, cpu, self.ghost.is_some()),
                    mine: human.contains(&fighter.id),
                };
                self.draw_side(&pen, g, m, &seat);
            }
            let strip_y = 30.5;
            let mut col_idx = [0usize; 2];
            let paused = self.paused;
            let strip_n = |side: usize| -> usize {
                if paused {
                    0
                } else if let Some(t) = team.filter(|t| !t.simul) {
                    t.names[side].len()
                } else {
                    partners.iter().filter(|f| f.side.min(1) == side).count()
                }
            };
            for side in 0..2 {
                let n = strip_n(side);
                if n == 0 {
                    continue;
                }
                let step = TILE_W + TILE_GAP;
                let sw = n as f32 * step + 5.0;
                let sx = if side == 0 { 4.0 } else { w - 4.0 - sw };
                glass(&p, s, sx, strip_y, sw, 16.0, 5.0, side_tint(side));
            }
            for f in &partners {
                let side = f.side.min(1);
                let j = col_idx[side];
                col_idx[side] += 1;
                let step = TILE_W + TILE_GAP;
                let tx = if side == 0 {
                    4.0 + 2.5 + j as f32 * step
                } else {
                    w - 4.0 - 2.5 - TILE_W - j as f32 * step
                };
                let c = p(tx + TILE_W / 2.0, strip_y + 2.0 + TILE_W / 2.0);
                let ratio = (f.life / f.life_max).clamp(0.0, 1.0);
                portrait(g, f, c, TILE_W / 2.0 * s, side);
                if !f.alive {
                    poly::circle(c, TILE_W / 2.0 * s, Color::new(0.0, 0.0, 0.05, 0.62));
                    let r = TILE_W * 0.26 * s;
                    draw_line(
                        c.x - r,
                        c.y - r,
                        c.x + r,
                        c.y + r,
                        1.8 * s,
                        Color::new(1.0, 0.3, 0.3, 0.95),
                    );
                    draw_line(
                        c.x - r,
                        c.y + r,
                        c.x + r,
                        c.y - r,
                        1.8 * s,
                        Color::new(1.0, 0.3, 0.3, 0.95),
                    );
                }
                let by = strip_y + 2.0 + TILE_W + 1.0;
                let bar = p(tx, by);
                poly::solid(
                    &[
                        bar,
                        bar + vec2(TILE_W * s, 0.0),
                        bar + vec2(TILE_W * s, 1.5 * s),
                        bar + vec2(0.0, 1.5 * s),
                    ],
                    Color::new(0.02, 0.03, 0.08, 0.7),
                );
                let fc = if !f.alive {
                    hex("#555566")
                } else if ratio < 0.25 {
                    hex("#ff7a2a")
                } else {
                    hex("#33d6a0")
                };
                poly::solid(
                    &[
                        bar,
                        bar + vec2(TILE_W * ratio * s, 0.0),
                        bar + vec2(TILE_W * ratio * s, 1.5 * s),
                        bar + vec2(0.0, 1.5 * s),
                    ],
                    fc,
                );
                if m.team_tag && f.alive {
                    let cd = m.tag_cooldown[side] as f32 / m.tag_cooldown_max.max(1) as f32;
                    let ready = cd <= 0.0;
                    let tbar = p(tx, by + 2.4);
                    poly::solid(
                        &[
                            tbar,
                            tbar + vec2(TILE_W * s, 0.0),
                            tbar + vec2(TILE_W * s, 1.2 * s),
                            tbar + vec2(0.0, 1.2 * s),
                        ],
                        Color::new(0.02, 0.03, 0.08, 0.7),
                    );
                    let fw = TILE_W * (1.0 - cd.clamp(0.0, 1.0)) * s;
                    poly::solid(
                        &[
                            tbar,
                            tbar + vec2(fw, 0.0),
                            tbar + vec2(fw, 1.2 * s),
                            tbar + vec2(0.0, 1.2 * s),
                        ],
                        if ready {
                            hex("#ffcc33")
                        } else {
                            hex("#4aa3ff")
                        },
                    );
                }
            }
            if let Some(t) = team.filter(|t| !t.simul) {
                for side in 0..2 {
                    let n = t.names[side].len();
                    for (k, (name, col)) in t.names[side].iter().enumerate() {
                        let ko = t.ko[side].get(k).copied().unwrap_or(false);
                        let cur = t.idx[side] == k;
                        let step = TILE_W + TILE_GAP;
                        let x = if side == 0 {
                            4.0 + 2.5 + k as f32 * step
                        } else {
                            w - 4.0 - 2.5 - TILE_W - k as f32 * step
                        };
                        let _ = n;
                        let c = p(x + TILE_W / 2.0, strip_y + 8.0);
                        let col = if ko {
                            Color::from_rgba(70, 70, 80, 255)
                        } else {
                            Color::from_rgba(col[0], col[1], col[2], 255)
                        };
                        let r = (if cur { 5.2 } else { 4.4 }) * s;
                        poly::circle(c, r, poly::with_a(col, 0.85));
                        poly::ring(
                            c,
                            r,
                            (if cur { 1.1 } else { 0.6 }) * s,
                            if cur {
                                hex("#ffcc33")
                            } else {
                                Color::new(1.0, 1.0, 1.0, 0.6)
                            },
                        );
                        if ko {
                            let rr = 2.0 * s;
                            draw_line(
                                c.x - rr,
                                c.y - rr,
                                c.x + rr,
                                c.y + rr,
                                1.6 * s,
                                Color::new(1.0, 0.3, 0.3, 0.95),
                            );
                            draw_line(
                                c.x - rr,
                                c.y + rr,
                                c.x + rr,
                                c.y - rr,
                                1.6 * s,
                                Color::new(1.0, 0.3, 0.3, 0.95),
                            );
                        } else {
                            text(
                                name.chars()
                                    .next()
                                    .map(|_| &name[..name.chars().next().unwrap().len_utf8()])
                                    .unwrap_or("?"),
                                x + TILE_W / 2.0,
                                strip_y + 8.0 + 1.7,
                                if cur { 5.2 } else { 4.4 },
                                WHITE,
                                Align::Center,
                                true,
                            );
                        }
                    }
                }
            }
            team_info::draw(
                &team_info::Panel {
                    text: &text,
                    outlined: &outlined,
                    w,
                    solo: human.len() == 1,
                    paused,
                    tiles: [strip_n(0), strip_n(1)],
                    leads: [team_label(m, team, 0), team_label(m, team, 1)],
                },
                m,
            );
            if let Some(g) = &self.ghost {
                ghost::draw(&p, &text, s, w, gt, g);
            }
            let (cx, cy) = (w / 2.0, 13.0);
            if show_timer {
                let t = if m.training || m.round_ticks == 0 {
                    "--".to_string()
                } else {
                    format!("{:02}", (m.timer + 59) / 60)
                };
                let urgent = !m.training && m.round_ticks > 0 && m.timer > 0 && m.timer <= 10 * 60;
                let pulse = if urgent {
                    1.0 + 0.18 * (1.0 - ((m.timer % 60) as f32 / 60.0))
                } else {
                    1.0
                };
                let frac = if m.training || m.round_ticks <= 0 {
                    1.0
                } else {
                    m.timer as f32 / m.round_ticks as f32
                };
                timer_ring::draw(
                    &p,
                    s,
                    gt,
                    timer_ring::Ring {
                        cx,
                        cy: cy + 0.5,
                        r: 10.5,
                        frac,
                        urgent,
                    },
                );
                outlined(
                    &t,
                    cx,
                    cy + 5.2 * pulse,
                    14.0 * pulse * (2.0 / t.chars().count().max(2) as f32),
                    if urgent { hex("#ff5a5a") } else { WHITE },
                    Align::Center,
                );
            }
            let team_rows = !partners.is_empty() || team.is_some();
            let cy0 = if team_rows { -5.0 } else { -15.0 };
            // combos
            for (side, att) in
                roots
                    .iter()
                    .enumerate()
                    .take(if hide_combo || self.paused { 0 } else { 2 })
            {
                let def = roots[1 - side];
                let c = &mut self.combo[side];
                let live = def.move_type == 'H'
                    && def.ghv.hitcount >= 2
                    && def.last_hit_by.is_some_and(|id| {
                        m.fighters.iter().any(|f| f.id == id && f.root == att.id)
                    });
                if live {
                    *c = (
                        def.ghv.hitcount,
                        combo_tier::shown_damage(c.3, def.life, att.combo_damage),
                        70,
                        c.3,
                    );
                } else {
                    *c = (
                        c.0,
                        c.1,
                        (c.2 - 1).max(0),
                        if def.move_type == 'H' { c.3 } else { def.life },
                    );
                }
                if side == 0 && m.training {
                    self.training_stats.observe(c.0, c.1, c.2 > 0);
                }
                if c.2 <= 0 || c.0 < 2 {
                    self.last_hits[side] = 0;
                    continue;
                }
                if c.0 > self.last_hits[side] {
                    self.pop[side] = 1.0;
                    self.last_hits[side] = c.0;
                }
                self.pop[side] = (self.pop[side] - 0.06).max(0.0);
                let a = (c.2 as f32 / 20.0).min(1.0);
                let x = if side == 1 {
                    w - 18.0
                } else if m.training
                    && training_data::history_visible(self.show_inputs, self.inputs.len())
                {
                    training_panel::BESIDE_INPUTS
                } else {
                    18.0
                };
                if self.comic.is_some() {
                    let native = att.def.source == ume_engine::chardef::Source::Native;
                    let worth = native
                        .then(|| (ume_engine::matchs::combo_scale(c.0) * 100.0).round() as i32);
                    let combo = comic::combo::Combo {
                        hits: c.0,
                        damage: c.1,
                        worth,
                        countered: att.move_countered > 0,
                        pop: self.pop[side],
                        seen: a,
                    };
                    let at = ui.to_virtual(p(x, cy0 + 60.0));
                    comic::combo::draw(ui, (at.x, at.y), side, &combo);
                    continue;
                }
                let al = if side == 0 { Align::Left } else { Align::Right };
                let heat = (c.0 as f32 / 12.0).min(1.0);
                let col = Color::new(1.0, 0.75 - 0.5 * heat, 0.25 - 0.1 * heat, a);
                let sc = 1.0 + 0.55 * self.pop[side] * self.pop[side];
                let ax = if side == 0 { x - 6.0 } else { x + 6.0 };
                for k in 0..3 {
                    let ww = (60.0 - k as f32 * 14.0) * (0.6 + 0.4 * a);
                    let o = if side == 0 { 0.0 } else { -ww };
                    let a0 = p(ax + o, cy0 + 58.0 + k as f32 * 3.0);
                    draw_rectangle(
                        a0.x,
                        a0.y,
                        ww * s,
                        1.2 * s,
                        Color::new(1.0, 0.7, 0.2, a * (0.5 - 0.15 * k as f32)),
                    );
                }
                combo_tier::draw_badges(
                    &p,
                    side,
                    &outlined,
                    x,
                    cy0,
                    c.0,
                    att.move_countered > 0,
                    a,
                    al,
                );
                outlined(
                    &c.0.to_string(),
                    x,
                    cy0 + 80.0 + 4.0 * (sc - 1.0),
                    24.0 * sc,
                    col,
                    al,
                );
                outlined(
                    crate::i18n::tr3("ACERTOS", "HITS", "GOLPES"),
                    x,
                    cy0 + 90.0,
                    9.0,
                    Color::new(1.0, 1.0, 1.0, a),
                    al,
                );
                outlined(
                    &format!("{} {}", c.1 as i32, crate::i18n::tr3("DANO", "DMG", "DAÑO")),
                    x,
                    cy0 + 99.0,
                    6.5,
                    Color::new(1.0, 0.9, 0.6, a),
                    al,
                );
                // modern-fighter proration: the next hit of this combo is worth this much
                if att.def.source == ume_engine::chardef::Source::Native {
                    let pct = (ume_engine::matchs::combo_scale(c.0) * 100.0).round() as i32;
                    let tag = [
                        poly_pt(p, x - if side == 0 { 2.0 } else { 52.0 }, cy0 + 102.0),
                        poly_pt(p, x + if side == 0 { 52.0 } else { 2.0 }, cy0 + 102.0),
                        poly_pt(p, x + if side == 0 { 49.0 } else { -1.0 }, cy0 + 108.5),
                        poly_pt(p, x - if side == 0 { 5.0 } else { 49.0 }, cy0 + 108.5),
                    ];
                    poly::grad_h(
                        &tag,
                        Color::new(0.5, 0.1, 0.1, 0.8 * a),
                        Color::new(0.1, 0.02, 0.05, 0.5 * a),
                    );
                    text(
                        &format!("{} {pct}%", crate::i18n::tr3("DANO", "DMG", "DAÑO")),
                        x + if side == 0 { 1.0 } else { -1.0 },
                        cy0 + 107.0,
                        5.2,
                        Color::new(1.0, 0.8, 0.75, a),
                        al,
                        true,
                    );
                }
            }
        }
        if let Some(a) = m.announce.as_ref().filter(|_| !self.paused) {
            if self.comic.is_some() {
                comic::announce(ui, &p, w, a)
            } else {
                announce::draw(ui, &p, s, w, a)
            }
        }
        if !self.paused {
            callout::draw(ui, &p, &outlined, s, gt, m, human, self.comic.is_some());
            ordeal_alert::draw(&p, &outlined, s, gt, m, human);
        }
        // face-off at the start of the first round: speech bubbles (side 0 speaks first, side 1 answers)
        let facing_off = m.round_state == 1
            && m.round_no == 1
            && m.intro_ticks > 0
            && !m.training
            && !self.paused;
        if self.comic.is_some() && !self.paused {
            self.picture.observe(g, m, human);
            self.picture.draw(ui, m);
        }
        if let Some(heads) = self.comic.filter(|_| facing_off) {
            comic::face_off(ui, m, &heads);
        } else if facing_off {
            face_off_box::draw(ui, &p, s, m, &self.heads);
        }
        if self.replay {
            let a = 0.6 + 0.4 * (gt * 3.0).sin().abs();
            draw_circle(
                p(w / 2.0 - 22.0, 29.0).x,
                p(0.0, 29.0).y,
                2.0 * s,
                Color::new(1.0, 0.2, 0.25, a),
            );
            text(
                "REPLAY",
                w / 2.0 + 2.0,
                31.0,
                6.0,
                Color::new(1.0, 1.0, 1.0, 0.9),
                Align::Center,
                true,
            );
        }
        if !self.paused {
            debug_panel::draw(&p, &text, s, w, m);
        }
        if m.training {
            text(
                crate::i18n::tr3("TREINO", "TRAINING", "ENTRENAMIENTO"),
                w / 2.0,
                30.0,
                6.0,
                Color::new(1.0, 1.0, 1.0, 0.8),
                Align::Center,
                true,
            );
            // attack data: last combo (hits + damage) stays on screen
            let (hits, dmg) = (self.combo[0].0, self.combo[0].1);
            if hits >= 2 {
                text(
                    &format!(
                        "{}  {hits} {} · {} {}",
                        crate::i18n::tr3("ÚLTIMO COMBO", "LAST COMBO", "ÚLTIMO COMBO"),
                        crate::i18n::tr3("ACERTOS", "HITS", "GOLPES"),
                        dmg as i32,
                        crate::i18n::tr3("DANO", "DMG", "DAÑO")
                    ),
                    w / 2.0,
                    38.0,
                    5.6,
                    hex("#ffcc33"),
                    Align::Center,
                    true,
                );
            }
            self.advantage.update(m);
            self.training
                .observe_data(training_data::from_fighter(roots[0]));
        }
        if m.training && !self.paused {
            let speed = if self.training_speed_label == "100%" {
                None
            } else {
                Some(self.training_speed_label)
            };
            training_panel::draw(
                &p,
                &text,
                s,
                w,
                dummy.unwrap_or_default(),
                training_infinite,
                speed,
            );
            training_stats_panel::draw(&self.training_stats, &p, &text, s, w);
            if let Some(ref res) = self.advantage.result {
                opacity::scope(opacity::ADVANTAGE, || {
                    advantage_draw::draw(res, &p, &text, s, w)
                });
            }
            training_data::draw(
                &self.training,
                self.advantage.result.map(|r| r.frames),
                &p,
                &text,
                s,
                w,
            );
            // input history (newest at the bottom): direction arrow, buttons, frames held
            if training_data::history_visible(self.show_inputs, self.inputs.len()) {
                let n = self.inputs.len();
                crate::hud_card::draw(
                    &crate::hud_card::Card {
                        at: p(6.0, 48.0),
                        size: vec2(62.0, n as f32 * 8.2 + 11.0) * s,
                        accent: side_color(0),
                        alpha: 1.0,
                    },
                    0.5 * s,
                );
                text(
                    crate::i18n::tr3("COMANDOS", "INPUTS", "COMANDOS"),
                    10.0,
                    55.0,
                    5.0,
                    Color::new(1.0, 1.0, 1.0, 0.85),
                    Align::Left,
                    true,
                );
                use ume_engine::input::k;
                for (i, (bits, fr)) in self.inputs.iter().enumerate() {
                    let y = 62.0 + i as f32 * 8.2;
                    let a = 0.45 + 0.55 * (i as f32 + 1.0) / n.max(1) as f32;
                    let (dx, dy) = (
                        (bits & k::R != 0) as i32 - (bits & k::L != 0) as i32,
                        (bits & k::D != 0) as i32 - (bits & k::U != 0) as i32,
                    );
                    let c = p(14.0, y - 2.0);
                    if dx != 0 || dy != 0 {
                        let ang = (dy as f32).atan2(dx as f32);
                        let r = 3.0 * s;
                        let (tip, l, rr) = (
                            c + vec2(ang.cos(), ang.sin()) * r,
                            c + vec2((ang + 2.5).cos(), (ang + 2.5).sin()) * r,
                            c + vec2((ang - 2.5).cos(), (ang - 2.5).sin()) * r,
                        );
                        draw_triangle(tip, l, rr, Color::new(0.4, 0.9, 1.0, a));
                    } else {
                        draw_circle(c.x, c.y, 0.9 * s, Color::new(1.0, 1.0, 1.0, a * 0.5));
                    }
                    text(
                        &training_data::notation(*bits, roots[0].facing),
                        22.0,
                        y,
                        5.0,
                        Color::new(1.0, 0.85, 0.3, a),
                        Align::Left,
                        true,
                    );
                    text(
                        &fr.to_string(),
                        64.0,
                        y,
                        4.6,
                        Color::new(1.0, 1.0, 1.0, a * 0.55),
                        Align::Right,
                        true,
                    );
                }
            }
        }
        if !self.paused {
            form_wheel::Pen {
                g: &mut *g,
                p: &p,
                text: &text,
                outlined: &outlined,
                s,
            }
            .draw(m);
        }
    }
}

const TILE_W: f32 = 10.5;
const TILE_GAP: f32 = 2.5;

fn side_tag(
    id: u32,
    side: usize,
    human: &[u32],
    cpu: &[u32],
    ghost: bool,
) -> Option<(&'static str, bool)> {
    if ghost && side == 1 {
        return Some((crate::i18n::t("ghost.tag"), false));
    }
    if let Some(k) = human.iter().position(|&h| h == id) {
        return Some((if k == 0 { "P1" } else { "P2" }, true));
    }
    if cpu.contains(&id) {
        return Some(("CPU", false));
    }
    let _ = side;
    None
}

fn team_label(m: &Match, team: Option<&TeamInfo>, side: usize) -> Option<String> {
    if let Some(n) = team.and_then(|t| t.names[side].first()) {
        if team.is_some_and(|t| t.names[side].len() > 1) {
            return Some(n.0.clone());
        }
    }
    m.team_leader(side)
}

fn glass(
    p: &impl Fn(f32, f32) -> Vec2,
    s: f32,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    tint: [f32; 3],
) {
    let a = p(x, y);
    if crate::lite::glass() && glass_panel(a.x, a.y, w * s, h * s, r * s, tint) {
        return;
    }
    let pts: Vec<Vec2> = poly::chamfer(x, y, w, h, r * 0.6)
        .into_iter()
        .map(|q| p(q.x, q.y))
        .collect();
    poly::grad_v(
        &pts,
        Color::new(
            0.16 + tint[0] * 0.12,
            0.18 + tint[1] * 0.1,
            0.28 + tint[2] * 0.1,
            0.62,
        ),
        Color::new(0.05, 0.06, 0.12, 0.62),
    );
    poly::outline(&pts, 0.8 * s, Color::new(1.0, 1.0, 1.0, 0.3));
}

/// Round avatar on a soft character-coloured glow: head crop of the idle sprite (M.U.G.E.N.: the 9000,x portrait) with a transparent background.
fn portrait(g: &mut Gfx, f: &Fighter, pc: Vec2, half: f32, side: usize) {
    if let Some((sp, img, full)) =
        crate::model3d::hud_portrait(&f.def).or_else(|| f.def.portrait_pick())
    {
        let img = portrait_thumb::fit(&img);
        let tex = g.texture(&img, sp.scale >= 0.99);
        let (iw, ih) = (img.w as f32, img.h as f32);
        let src = Rect::new(0.0, 0.0, iw, ih);
        let hh = half * 2.0;
        let fit = (hh / src.w).min(hh / src.h);
        let (ww, wh) = (src.w * fit, src.h * fit);
        let (x0, y0) = (pc.x - ww / 2.0, pc.y - wh / 2.0);
        let flip = side == 1 && !full;
        draw_texture_ex(
            &tex,
            x0,
            y0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(ww, wh)),
                source: Some(src),
                flip_x: flip,
                ..Default::default()
            },
        );
    }
}
