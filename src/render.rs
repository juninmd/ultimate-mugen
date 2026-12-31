use crate::gfx::*;
use crate::postfx::PostFx;
use crate::stagefx::{Ctx, StageReact};
use crate::stages::ambience::{draw_profile, ImageRect};
use crate::stages::{Particle, Stage, StageArt, StageKind};
use crate::ui::Ui;
use crate::vfx::{FxParams, Vfx};
use std::collections::HashMap;
use std::sync::Arc;
use ume_engine::chardef::{AnimFrame, Blend, CharDef, ImageData, Sprite};
use ume_engine::fighter::Fighter;
use ume_engine::matchs::Match;
use ume_engine::palette::{BlendMode, PalParams};

mod arena_cull;
mod debug;
mod flash_guard;
mod flat_color;
mod floor_scroll;
mod high_sky;
mod inked;
mod layers;
mod mirages;
mod mugen_layers;
mod off_screen;
pub(crate) mod placed;
mod placement;
mod pov;
pub(crate) mod still;
pub use placed::PlacedSprite;
mod projector;
mod rim;
#[cfg(feature = "model3d")]
mod ring;
mod sky;
mod story_loop;
mod street_marker;
mod team_marker;
mod warm;
mod wide_image;
use layers::draw_object_shadows;
use placement::{Placement, Pose};

pub struct Gfx {
    tex: HashMap<u64, Texture2D>,
    indexed: HashMap<(usize, u32, u32), IndexedTexture>,
    palettes: HashMap<usize, (Arc<Vec<u8>>, Palette)>,
    pub view_scale: f32,
    pub ox: f32,
    pub oy: f32,
    pub post: PostFx,
    flush_cache: bool,
    /** impact-effects intensity (0.4 reduced · 1 normal · 1.3 intense) */
    pub fx_gain: f32,
    pub ring: Option<crate::ring3d::View>,
    pub seen: projector::Seen,
}

impl Gfx {
    pub fn new() -> Self {
        Gfx {
            tex: HashMap::new(),
            indexed: HashMap::new(),
            palettes: HashMap::new(),
            view_scale: 3.0,
            ox: 0.0,
            oy: 0.0,
            post: PostFx::new(),
            flush_cache: false,
            fx_gain: 1.0,
            ring: None,
            seen: Default::default(),
        }
    }
    pub fn texture(&mut self, img: &Arc<ImageData>, nearest: bool) -> Texture2D {
        self.tex
            .entry(img.id)
            .or_insert_with(|| {
                let t = ume_formats::perf::time(&format!("tex:upload {}x{}", img.w, img.h), || {
                    Texture2D::from_rgba_transient(img.w as u16, img.h as u16, img.rgba().clone())
                });
                t.set_filter(if nearest {
                    FilterMode::Nearest
                } else {
                    FilterMode::Linear
                });
                t
            })
            .clone()
    }
    pub fn palette(&mut self, pal: &Arc<Vec<u8>>) -> Palette {
        self.palettes
            .entry(Arc::as_ptr(pal) as usize)
            .or_insert_with(|| (pal.clone(), Palette::from_rgba(pal)))
            .1
            .clone()
    }
    pub fn sprite_tex(
        &mut self,
        def: &CharDef,
        key: (i32, i32),
        remap: &[((i32, i32), (i32, i32))],
    ) -> Option<SpriteTex> {
        let spr = def.sprites.get(&key)?;
        self.sprite_tex_for(def, key, spr, remap)
    }

    pub fn sprite_tex_for(
        &mut self,
        def: &CharDef,
        key: (i32, i32),
        spr: &Sprite,
        remap: &[((i32, i32), (i32, i32))],
    ) -> Option<SpriteTex> {
        if let Some(ix) = def.indexed.get(&key) {
            let pal = if remap.is_empty() {
                ix.palette.as_ref()
            } else {
                def.remap_palette(key, remap).or(ix.palette.as_ref())
            };
            if let Some(pal) = pal.filter(|_| ix.w > 0 && ix.h > 0) {
                let palette = self.palette(pal);
                let tex = self
                    .indexed
                    .entry((ix.pixels.id(), ix.w, ix.h))
                    .or_insert_with(|| {
                        let pixels = ix.pixels.clone();
                        IndexedTexture::new(ix.w, ix.h, move || pixels.read())
                    })
                    .clone();
                return Some(SpriteTex::Indexed(tex, palette));
            }
        }
        let img = spr.image.as_ref()?;
        Some(SpriteTex::Rgba(self.texture(img, spr.scale >= 0.99)))
    }
    pub fn trim(&mut self, keep: usize) {
        if self.tex.len() + self.indexed.len() > keep {
            self.tex.clear();
            self.indexed.clear();
            self.palettes.clear();
        }
    }
    /// Ask for a texture-cache flush at the start of the next frame (never mid-frame: pending draw batches still reference the textures).
    pub fn trim_next_frame(&mut self) {
        self.flush_cache = true;
    }
    pub fn begin_frame(&mut self) {
        if self.flush_cache {
            self.flush_cache = false;
            self.tex.clear();
            self.indexed.clear();
            self.palettes.clear();
        }
    }
    pub fn fit(&mut self, vw: f32, vh: f32) {
        let (w, h) = (screen_width(), screen_height());
        self.view_scale = (w / vw).min(h / vh);
        self.ox = (w - vw * self.view_scale) / 2.0;
        self.oy = (h - vh * self.view_scale) / 2.0;
    }
}

#[derive(Clone)]
pub enum SpriteTex {
    Rgba(Texture2D),
    Indexed(IndexedTexture, Palette),
}

impl SpriteTex {
    pub fn draw(&self, x: f32, y: f32, c: Color, p: DrawTextureParams) {
        match self {
            SpriteTex::Rgba(t) => draw_texture_ex(t, x, y, c, p),
            SpriteTex::Indexed(t, pal) => draw_indexed_ex(t, pal, x, y, c, p),
        }
    }
    pub fn prefetch(&self, max_occupancy: f32) -> bool {
        match self {
            SpriteTex::Rgba(t) => t.prefetch(max_occupancy),
            SpriteTex::Indexed(t, _) => t.prefetch(max_occupancy),
        }
    }
}

pub struct DrawOpts<'a> {
    pub alpha: f32,
    pub add: bool,
    pub sub: bool,
    pub flash: f32,
    pub tint: Color,
    pub angle: f32,
    pub vflip: bool,
    pub explod: bool,
    pub pal: Option<PalParams>,
    pub remap: &'a [((i32, i32), (i32, i32))],
}
impl<'a> Default for DrawOpts<'a> {
    fn default() -> Self {
        DrawOpts {
            alpha: 1.0,
            add: false,
            sub: false,
            flash: 0.0,
            tint: WHITE,
            angle: 0.0,
            vflip: false,
            explod: false,
            pal: None,
            remap: &[],
        }
    }
}

pub struct MatchRenderer {
    pub debug: bool,
    pub particles: Vec<Particle>,
    /** ids of human-controlled fighters (get the ▼ marker) */
    pub human: Vec<u32>,
    pub squash: Vec<[f32; 2]>,
    /** animated + reactive stage layer (see `stagefx`: `fx.react(&[Impulse])`) */
    pub fx: StageReact,
    sky: sky::SkyCache,
    pub ring: crate::ring3d::Stage,
    flash_guard: flash_guard::FlashGuard,
    high_sky: high_sky::HighSky,
    /// cosmetic first-person POV illusion (render-only, off by default)
    pub pov: bool,
}

impl MatchRenderer {
    pub fn new(stage: &Stage) -> Self {
        let particles = match &stage.art {
            StageArt::Procedural { particles, .. } => particles.clone(),
            _ => vec![],
        };
        let mut fx = StageReact::new(stage.kind).with_id(stage.id);
        if let StageArt::Illustrated { image, span, .. } = &stage.art {
            if *span <= 0.0 {
                fx.light_from(image);
            }
        }
        MatchRenderer {
            debug: false,
            particles,
            human: vec![],
            squash: vec![],
            fx,
            sky: Default::default(),
            ring: Default::default(),
            flash_guard: Default::default(),
            high_sky: Default::default(),
            pov: false,
        }
    }
    pub(super) fn sx(m: &Match, x: f32) -> f32 {
        x - m.camera.x + m.view_w / 2.0
    }
    pub(super) fn sy(m: &Match, y: f32) -> f32 {
        y - m.camera.y + m.stage.zoffset
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_sprite(
        g: &mut Gfx,
        m: &Match,
        def: &CharDef,
        fr: &AnimFrame,
        x: f32,
        y: f32,
        facing: f32,
        lscl: f32,
        extra: [f32; 2],
        o: &DrawOpts<'_>,
        shx: f32,
        shy: f32,
    ) {
        let Some(spr) = def.sprites.get(&(fr.group, fr.index)) else {
            return;
        };
        let s = g.view_scale;
        let pose = Pose {
            x,
            y,
            facing,
            lscl,
            scale: extra,
            vflip: o.vflip,
            explod: o.explod,
        };
        let placement = Placement::new(m, def, spr, fr, &pose, [shx, shy]);
        if g.ring.is_none() && placement.off_view([m.view_w, m.view_h], o.angle != 0.0) {
            return;
        }
        let Some(tex) = g.sprite_tex_for(def, (fr.group, fr.index), spr, &o.remap) else {
            return;
        };
        let Placement {
            anchor: [px, py],
            left,
            top,
            w,
            h,
            flip,
            vflip,
        } = placement;
        let mut params = DrawTextureParams {
            dest_size: Some(vec2(w * s, h * s)),
            flip_x: flip,
            flip_y: vflip,
            rotation: -o.angle.to_radians() * facing,
            pivot: Some(vec2(g.ox + px * s, g.oy + py * s)),
            ..Default::default()
        };
        let sub = o.sub || (matches!(fr.blend, Blend::Sub) && !o.add);
        let add = !sub && (o.add || matches!(fr.blend, Blend::Add | Blend::Add1));
        let mut c = o.tint;
        c.a *= if add {
            o.alpha * g.glow(x, w, h)
        } else {
            o.alpha
        };
        if let Some((sa, _)) = fr.alpha {
            c.a *= (sa as f32 / 256.0).min(1.0);
        }
        let pal = o.pal.filter(|p| !p.is_identity() && !sub);
        params.pal_fx = pal.map(|p| PalFx {
            add: p.add.map(|v| v / 255.0),
            mul: p.mul.map(|v| v / 256.0),
            color: p.color / 256.0,
            invert: p.invert,
            hue: p.hue,
        });
        if add {
            set_blend(GfxBlend::Add);
        } else if sub {
            set_blend(GfxBlend::Sub);
        }
        if o.flash > 0.0 {
            tex.draw(g.ox + left * s, g.oy + top * s, c, params.clone());
            if add || sub {
                set_blend(GfxBlend::Alpha);
            }
            set_blend(GfxBlend::Add);
            params.pal_fx = None;
            tex.draw(
                g.ox + left * s,
                g.oy + top * s,
                Color::new(1.0, 1.0, 1.0, o.flash),
                params,
            );
            set_blend(GfxBlend::Alpha);
        } else {
            tex.draw(g.ox + left * s, g.oy + top * s, c, params);
            if add || sub {
                set_blend(GfxBlend::Alpha);
            }
        }
    }

    /// Draws the world (stage, reflections, fighters, particles) with the cinematic camera; returns the post-processing parameters.
    pub fn draw(
        &mut self,
        g: &mut Gfx,
        m: &Match,
        stage: &Stage,
        vfx: &mut Vfx,
        ui: &Ui,
    ) -> FxParams {
        #[cfg(feature = "model3d")]
        if m.ring3d.is_some() {
            return self.draw_ring(g, m, stage, vfx, ui);
        }
        g.fit(m.view_w, m.view_h);
        let tweaks = crate::tweaks::current();
        let (gain, reduce_motion, shake_reduced, flash_reduced) = (
            g.fx_gain,
            tweaks.reduce_motion,
            tweaks.shake_reduced(),
            tweaks.flash_reduced(),
        );
        clear_background(BLACK);
        let (mut shx, mut shy) = (0.0, 0.0);
        if m.shake_time > 0 && !shake_reduced {
            if m.shake_vertical() {
                shy = m.shake_offset();
            }
            if m.shake_horizontal() {
                shx = (rand::gen_range(-0.5, 0.5)) * m.shake_ampl.abs() * 0.3;
            }
        }
        let (tx, ty) = vfx.shake(if shake_reduced { 0.0 } else { gain });
        shx += tx;
        shy += ty + m.sky_lift;
        // cinematic camera: punch-in on hits, KO / super zoom about the action
        let (s0, ox0, oy0) = (g.view_scale, g.ox, g.oy);
        self.squash = (0..m.fighters.len())
            .map(|i| {
                if gain > 0.0 {
                    vfx.squash_scale(i)
                } else {
                    [1.0, 1.0]
                }
            })
            .collect();
        let camera_gain = if reduce_motion { 0.0 } else { gain };
        let (mut zoom, mut focus) = vfx.camera(m, camera_gain);
        if self.pov {
            (zoom, focus) = pov::camera(m, &self.human, zoom, focus);
        }
        let (fvx, fvy) = (
            focus.0 - m.camera.x + m.view_w / 2.0,
            focus.1 - m.view_top() + m.stage.zoffset,
        );
        let fvy = fvy + (m.view_h * 0.5 - fvy) * (m.sky_lift / m.view_h).min(1.0);
        let center = vfx.shot.center(m, zoom, (fvx, fvy), camera_gain);
        let on_screen = |at: (f32, f32)| {
            (
                ox0 + (m.view_w * 0.5 + (at.0 - center.0) * zoom) * s0,
                oy0 + (m.view_h * 0.5 + (at.1 - center.1) * zoom) * s0,
            )
        };
        g.view_scale = s0 * zoom;
        (g.ox, g.oy) = on_screen((0.0, 0.0));
        let s = g.view_scale;
        self.fx.begin_frame(m, gain);
        crate::stagelook::select(stage.kind);
        vfx.comic.see(g, m, shx, shy);
        if let Some((ink, at)) = vfx.inked(gain) {
            let blow = on_screen((
                at.0 - m.camera.x + m.view_w / 2.0,
                at.1 - m.view_top() + m.stage.zoffset,
            ));
            let view = Rect::new(ox0, oy0, m.view_w * s0, m.view_h * s0);
            self.draw_inked(
                g,
                m,
                &inked::Page {
                    ink,
                    view,
                    blow,
                    at: at.0,
                    ui,
                },
                [shx, shy],
            );
            (g.view_scale, g.ox, g.oy) = (s0, ox0, oy0);
            return vfx.params(0.0, (0.5, 0.5), 0.0);
        }
        if m.power_arena {
            crate::power_arena::draw(g, m, shx, shy);
        } else {
            self.draw_stage(g, m, stage, false, shx, shy);
            self.draw_props(g, m, stage, false);
            self.high_sky.draw(g, m, stage, shy);
            crate::story::objects_art::draw(g, m, false, shx, shy);
        }
        if self.pov {
            pov::draw_floor(g, m, shx, shy);
        }
        if m.pause.as_ref().is_some_and(|p| p.darken) {
            draw_rectangle(
                g.ox,
                g.oy,
                m.view_w * s,
                m.view_h * s,
                Color::new(0.0, 0.0, 0.04, 0.62),
            );
        }
        if gain > 0.0 {
            vfx.draw_back(g, m, shx, shy);
        }
        let global_noshadow = m.global_asserts & ume_engine::flags::gsf::GLOBALNOSHADOW != 0
            || !crate::lite::shadows();
        // soft contact shadows (3 layered ellipses)
        for f in m.fighters.iter().filter(|_| {
            matches!(
                stage.art,
                StageArt::Procedural { .. } | StageArt::Illustrated { .. }
            )
        }) {
            if f.destroyed
                || (f.is_helper && !f.helper_player)
                || f.has_assert(
                    ume_engine::flags::asf::INVISIBLE | ume_engine::flags::asf::NOSHADOW,
                )
                || global_noshadow
            {
                continue;
            }
            let hgt = (-f.pos.y).max(0.0);
            let r = 22.0 * (1.0 - hgt / 200.0).max(0.4);
            let a = 0.17 * (1.0 - hgt / 150.0).max(0.3);
            for k in 0..3 {
                draw_ellipse(
                    g.ox + (Self::sx(m, f.pos.x) + shx) * s,
                    g.oy + (Self::sy(m, f.lane) + shy) * s,
                    r * (1.0 + 0.25 * (2 - k) as f32) * s,
                    r * 0.22 * (1.0 + 0.25 * (2 - k) as f32) * s,
                    0.0,
                    Color::new(0.0, 0.0, 0.0, a),
                );
            }
        }
        if let StageArt::Mugen(bg) = &stage.art {
            let (sh, refl) = (&bg.stage.shadow, bg.stage.reflection);
            for f in &m.fighters {
                if f.destroyed
                    || f.has_assert(
                        ume_engine::flags::asf::INVISIBLE | ume_engine::flags::asf::NOSHADOW,
                    )
                    || global_noshadow
                {
                    continue;
                }
                let Some(fr) = f.sprite_frame() else { continue };
                let fr = &*fr;
                if sh.intensity > 0.0 {
                    let tint = Color::new(
                        sh.color[0] / 255.0,
                        sh.color[1] / 255.0,
                        sh.color[2] / 255.0,
                        1.0,
                    );
                    let o = DrawOpts {
                        alpha: sh.intensity / 256.0,
                        tint,
                        vflip: true,
                        ..Default::default()
                    };
                    Self::draw_sprite(
                        g,
                        m,
                        f.sprite_def(),
                        fr,
                        f.pos.x,
                        -f.pos.y * sh.yscale + f.lane,
                        f.facing,
                        f.lscl,
                        [f.sprite_scale()[0], f.sprite_scale()[1] * sh.yscale.abs()],
                        &o,
                        shx,
                        shy,
                    );
                }
                if refl > 0.0 {
                    let o = DrawOpts {
                        alpha: refl / 256.0,
                        add: true,
                        vflip: true,
                        ..Default::default()
                    };
                    Self::draw_sprite(
                        g,
                        m,
                        f.sprite_def(),
                        fr,
                        f.pos.x,
                        -f.pos.y + f.lane,
                        f.facing,
                        f.lscl,
                        f.sprite_scale(),
                        &o,
                        shx,
                        shy,
                    );
                }
            }
        }
        if !global_noshadow {
            draw_object_shadows(g, m, &stage.art, shx, shy);
        }
        // floor reflections (procedural stages)
        if matches!(
            stage.art,
            StageArt::Procedural { .. } | StageArt::Illustrated { .. }
        ) && gain > 0.0
        {
            for f in &m.fighters {
                if f.destroyed
                    || (f.is_helper && !f.helper_player)
                    || f.has_assert(
                        ume_engine::flags::asf::INVISIBLE | ume_engine::flags::asf::NOSHADOW,
                    )
                    || global_noshadow
                {
                    continue;
                }
                self.draw_reflection(g, m, f, shx, shy);
            }
        }
        team_marker::draw_rings(g, m, &self.human, shx, shy);
        street_marker::draw(g, m, &self.human, shx, shy);
        self.flash_guard
            .begin(m.game_time, if flash_reduced { 0.0 } else { gain });
        self.flash_guard.offer_env_color(m);
        if let Some((t, c)) = m.flash.filter(|(_, c)| {
            c[3] > 0.0 && gain > 0.2 && !flash_reduced && !flash_guard::is_guarded_env_color(*c)
        }) {
            draw_rectangle(
                ox0,
                oy0,
                m.view_w * s0,
                m.view_h * s0,
                Color::new(
                    c[0] / 255.0,
                    c[1] / 255.0,
                    c[2] / 255.0,
                    (t as f32 / 10.0).min(0.85),
                ),
            );
        }
        // ordered draw list
        enum It {
            F(usize),
            P(usize),
            E(usize),
        }
        let mut items: Vec<(i32, usize, It)> = vec![];
        let mut ord = 0;
        let explod_shown: Vec<bool> = m
            .explods
            .iter()
            .map(|e| !self.flash_guard.takes_explod(m, e))
            .collect();
        for (i, e) in m.explods.iter().enumerate() {
            if e.under && explod_shown[i] {
                items.push((-100 + e.spr_priority, ord, It::E(i)));
                ord += 1;
            }
        }
        for (i, f) in m.fighters.iter().enumerate() {
            if !f.destroyed && arena_cull::in_view(m, f) && !self.flash_guard.takes_helper(m, i) {
                items.push((
                    f.spr_priority + (f.lane / 6.0) as i32
                        - if f.has_assert(ume_engine::flags::asf::DRAWUNDER) {
                            1000
                        } else {
                            0
                        },
                    ord,
                    It::F(i),
                ));
                ord += 1;
            }
        }
        for (i, p) in m.projectiles.iter().enumerate() {
            if self.flash_guard.takes_projectile(m, p) {
                continue;
            }
            items.push((
                p.spr_priority + (m.depth_of(&p.drift) / 6.0) as i32,
                ord,
                It::P(i),
            ));
            ord += 1;
        }
        for (i, e) in m.explods.iter().enumerate() {
            if !e.under && explod_shown[i] {
                items.push((
                    if e.on_top {
                        1000 + e.spr_priority
                    } else {
                        e.spr_priority + (m.depth_of(&e.drift) / 6.0) as i32
                    },
                    ord,
                    It::E(i),
                ));
                ord += 1;
            }
        }
        items.sort_by_key(|x| (x.0, x.1));
        let whole_view = Rect::new(ox0, oy0, m.view_w * s0, m.view_h * s0);
        self.flash_guard.draw(whole_view, true);
        for (_, _, it) in items {
            match it {
                It::F(i) => {
                    if !crate::model3d::draw(g, m, &m.fighters[i], shx, shy) {
                        self.draw_with_images(g, m, i, shx, shy)
                    }
                }
                It::P(i) => {
                    let p = &m.projectiles[i];
                    if let Some(fr) = p.cur.frame() {
                        Self::draw_sprite(
                            g,
                            m,
                            &p.cur.def,
                            fr,
                            p.pos.x,
                            p.pos.y + m.depth_of(&p.drift),
                            p.facing,
                            p.lscl,
                            p.scale,
                            &DrawOpts {
                                explod: placement::own_size(&p.cur.def),
                                ..Default::default()
                            },
                            shx,
                            shy,
                        );
                    }
                }
                It::E(i) => {
                    let e = &m.explods[i];
                    let remap = m
                        .idx(e.owner)
                        .map(|o| m.fighters[o].remap.as_slice())
                        .unwrap_or(&[]);
                    let pal = if e.own_pal {
                        None
                    } else {
                        m.idx(e.owner).map(|o| m.fighter_pal(o))
                    };
                    if let Some(fr) = e.cur.frame() {
                        let p = e.world_pos(ume_engine::fighter::V2 {
                            x: m.camera.x,
                            y: m.view_top(),
                        });
                        Self::draw_sprite(
                            g,
                            m,
                            &e.cur.def,
                            fr,
                            p.x,
                            p.y + m.depth_of(&e.drift),
                            e.facing,
                            e.lscl,
                            e.scale,
                            &DrawOpts {
                                add: e.add,
                                vflip: e.vfacing < 0.0,
                                explod: e.cur.def.source == ume_engine::chardef::Source::Mugen,
                                remap,
                                pal,
                                alpha: e.alpha,
                                angle: e.angle,
                                ..Default::default()
                            },
                            shx,
                            shy,
                        );
                    }
                }
            }
        }
        if !m.power_arena {
            crate::story::objects_art::draw(g, m, true, shx, shy);
            self.draw_stage(g, m, stage, true, shx, shy);
            self.draw_props(g, m, stage, true);
        }
        self.flash_guard.draw(whole_view, false);
        team_marker::draw_overhead(g, m, &self.human, ui, shx, shy);
        crate::ordeal_stage::front(g, m, shx, shy);
        if gain > 0.0 {
            vfx.draw_world(g, m, shx, shy, ui);
        }
        if self.debug {
            self.draw_debug(g, m);
        }
        // back to the plain view transform for screen-space overlays
        g.seen = projector::Seen {
            scale: g.view_scale,
            ox: g.ox,
            oy: g.oy,
        };
        (g.view_scale, g.ox, g.oy) = (s0, ox0, oy0);
        let s = g.view_scale;
        off_screen::draw(m, &self.human, ui, s, on_screen);
        let focus_screen = on_screen((fvx, fvy));
        if gain > 0.0 {
            vfx.draw_sky(gain);
            vfx.draw_lines(focus_screen, gain);
        }
        if let Some((t, c)) = m.flash.filter(|(_, c)| {
            c[3] == 0.0 && gain > 0.2 && !flash_reduced && !flash_guard::is_guarded_env_color(*c)
        }) {
            draw_rectangle(
                g.ox,
                g.oy,
                m.view_w * s,
                m.view_h * s,
                Color::new(
                    c[0] / 255.0,
                    c[1] / 255.0,
                    c[2] / 255.0,
                    (t as f32 / 10.0).min(0.85),
                ),
            );
        }
        if self.pov {
            pov::draw_limbs(g, m, &self.human);
        }
        // letterbox bars
        let (w, h) = (screen_width(), screen_height());
        if g.ox > 0.0 {
            draw_rectangle(0.0, 0.0, g.ox, h, BLACK);
            draw_rectangle(w - g.ox, 0.0, g.ox, h, BLACK);
        }
        if g.oy > 0.0 {
            draw_rectangle(0.0, 0.0, w, g.oy, BLACK);
            draw_rectangle(0.0, h - g.oy, w, g.oy, BLACK);
        }
        let bloom = if matches!(stage.art, StageArt::Mugen(_)) {
            0.35
        } else {
            0.5
        };
        let mut p = vfx.params(
            gain.max(0.0),
            (focus_screen.0 / w, focus_screen.1 / h),
            bloom,
        );
        if flash_reduced {
            p.flash = 0.0;
            p.invert = 0.0;
        }
        self.fx.grade(&mut p, gain);
        crate::stagelook::grade(&mut p, stage.kind, m.game_time as f32);
        p
    }

    /// Glossy floor reflection: the sprite mirrored about the floor line as a vertex-coloured strip mesh — it fades out with distance
    /// from the feet (per-vertex alpha) and wobbles horizontally on water / wet stages. Strength comes from the stage look.
    fn draw_reflection(&self, g: &mut Gfx, m: &Match, f: &Fighter, shx: f32, shy: f32) {
        let Some(fr) = f.sprite_frame() else { return };
        let fr = &*fr;
        let (gloss, wobble) = crate::mirage::gloss(m).unwrap_or_else(|| self.fx.gloss());
        let hgt = (-f.pos.y).max(0.0);
        let a0 = gloss.max(0.12) * (1.0 - hgt / 170.0).max(0.0);
        if a0 <= 0.01 {
            return;
        }
        if f.def.source == ume_engine::chardef::Source::Mugen {
            let tint = self.fx.ambient(f.pos.x, m.camera.x);
            let o = DrawOpts {
                alpha: a0,
                tint,
                vflip: true,
                ..Default::default()
            };
            Self::draw_sprite(
                g,
                m,
                f.sprite_def(),
                fr,
                f.pos.x,
                -f.pos.y + f.lane,
                f.facing,
                f.lscl,
                f.sprite_scale(),
                &o,
                shx,
                shy,
            );
            return;
        }
        let def = f.sprite_def();
        let Some(spr) = def.sprites.get(&(fr.group, fr.index)) else {
            return;
        };
        let Some(img) = def.rgba_sprite((fr.group, fr.index)) else {
            return;
        };
        let s = g.view_scale;
        let tex = g.texture(&img, spr.scale >= 0.99);
        let (xs, ys) = (
            def.c("size.xscale", 1.0) as f32,
            def.c("size.yscale", 1.0) as f32,
        );
        let k = spr.scale * f.lscl;
        let (kx, ky) = (
            k * xs * f.draw_scale[0] * fr.xscale,
            k * ys * f.draw_scale[1] * fr.yscale,
        );
        let mut flip = f.facing < 0.0;
        if fr.flip_h {
            flip = !flip;
        }
        let px = Self::sx(m, f.pos.x) + fr.x * f.lscl * xs * f.facing + shx;
        let py = Self::sy(m, -f.pos.y + f.lane) + fr.y * f.lscl * ys + shy;
        let (w, h) = (spr.width * kx, spr.height * ky);
        let left = if flip {
            px - (spr.width - spr.axis_x) * kx
        } else {
            px - spr.axis_x * kx
        };
        // mirror about the floor line (not about the feet): a jumping fighter's image must not hang in mid-air
        let floor = Self::sy(m, 0.0) + shy;
        let bottom = py + (spr.height - spr.axis_y) * ky;
        let top = 2.0 * floor - bottom;
        if bottom > floor + 46.0 {
            return;
        }
        let reach = (floor + 46.0 - top).clamp(1.0, h);
        let rows = 12usize;
        let tint = self.fx.ambient(f.pos.x, m.camera.x);
        let (u0, u1) = if flip { (1.0, 0.0) } else { (0.0, 1.0) };
        let t = self.fx.time();
        let mut vertices = Vec::with_capacity((rows + 1) * 2);
        for j in 0..=rows {
            let q = j as f32 / rows as f32;
            let y = top + q * reach;
            let d = ((y - floor) / 46.0).clamp(0.0, 1.0);
            let a = a0 * (1.0 - d * d * (3.0 - 2.0 * d)) * if y < floor { 0.0 } else { 1.0 };
            let wob = wobble * (t * 4.0 + (y - floor) * 0.5).sin() * (0.5 + d * 1.6);
            let v = 1.0 - q * reach / h;
            let c = Color::new(tint.r * 0.8, tint.g * 0.9, tint.b, a);
            vertices.push(Vertex::new(
                g.ox + (left + wob) * s,
                g.oy + y * s,
                0.0,
                u0,
                v,
                c,
            ));
            vertices.push(Vertex::new(
                g.ox + (left + w + wob) * s,
                g.oy + y * s,
                0.0,
                u1,
                v,
                c,
            ));
        }
        let mut indices = Vec::with_capacity(rows * 6);
        for j in 0..rows {
            let b = (j * 2) as u16;
            indices.extend([b, b + 1, b + 2, b + 1, b + 3, b + 2]);
        }
        draw_mesh(&Mesh {
            vertices,
            indices,
            texture: Some(tex),
        });
    }

    fn draw_fighter(&self, g: &mut Gfx, m: &Match, f: &Fighter, fi: usize, shx: f32, shy: f32) {
        if f.has_assert(ume_engine::flags::asf::INVISIBLE) {
            return;
        }
        if let Some(ai) = f.after_image.as_ref().filter(|_| crate::lite::afterimage()) {
            let shown = ai.params.shown(ai.trail.len(), ai.length);
            for (k, &i) in shown.iter().enumerate().rev() {
                let t = &ai.trail[i];
                let fr = AnimFrame {
                    group: t.group,
                    index: t.index,
                    x: t.fx,
                    y: t.fy,
                    time: 1,
                    flip_h: t.flip_h,
                    flip_v: false,
                    blend: Blend::None,
                    alpha: None,
                    xscale: 1.0,
                    yscale: 1.0,
                    angle: 0.0,
                    clsn1: vec![],
                    clsn2: vec![],
                    interp: None,
                };
                let tr = ai.params.trans;
                let o = DrawOpts {
                    alpha: tr.src / 256.0,
                    add: matches!(tr.mode, BlendMode::Add | BlendMode::Add1),
                    sub: tr.mode == BlendMode::Sub,
                    pal: Some(ai.params.image_params(k)),
                    remap: &f.remap,
                    ..Default::default()
                };
                Self::draw_sprite(
                    g,
                    m,
                    f.sprite_def(),
                    &f.own_sprite(&fr),
                    t.x,
                    t.y,
                    t.facing,
                    f.lscl,
                    f.sprite_scale(),
                    &o,
                    shx,
                    shy,
                );
            }
        }
        let Some(mut frame) = projector::shown_frame(m, f) else {
            return;
        };
        if let Some((_, to, _t)) = f
            .sprite_remap
            .iter()
            .find(|(from, _, t)| *t != 0 && *from == (frame.group, frame.index))
        {
            frame.group = to.0;
            frame.index = to.1;
        }
        let mut extra = f.sprite_scale();
        let mut angle_extra = 0.0;
        if let Some((scale, angle, _, t)) = f.sprite_transform {
            if t != 0 {
                extra = [extra[0] * scale, extra[1] * scale];
                angle_extra = angle;
            }
        }
        let fr = {
            if f.form > 0 && frame.group == 1 {
                let g = 1 + f.form as i32;
                if f.sprite_def().sprites.contains_key(&(g, frame.index)) {
                    frame.group = g;
                } else if f.sprite_def().sprites.contains_key(&(2, frame.index)) {
                    frame.group = 2;
                }
            }
            &frame
        };
        let mut x = f.pos.x + f.draw_offset.x * f.facing;
        let hit = f.hit_shake > 0 && f.move_type == 'H';
        if hit {
            x += if f.hit_shake % 2 == 1 { 1.5 } else { -1.5 };
        }
        let mut o = DrawOpts {
            angle: if f.angle_draw { f.angle } else { 0.0 },
            tint: self.fx.ambient(f.pos.x, m.camera.x),
            ..Default::default()
        };
        if hit
            && f.hit_shake % 4 < 2
            && !f.ghv.guarded
            && g.fx_gain > 0.2
            && !crate::tweaks::current().flash_reduced()
        {
            o.flash = 0.55;
        }
        let pal = m.fighter_pal(fi);
        if !pal.is_identity() {
            o.pal = Some(pal);
        }
        o.remap = &f.remap;
        if let Some(t) = &f.trans {
            match t.mode {
                BlendMode::Add | BlendMode::Add1 => {
                    o.add = true;
                    o.alpha = t.src / 256.0;
                }
                BlendMode::Sub => {
                    o.sub = true;
                    o.alpha = t.src / 256.0;
                }
                BlendMode::AddAlpha => {
                    o.alpha = t.src / 256.0;
                }
                BlendMode::None => {}
            }
        }
        // awakened form: warm tint + pulsing halo in the form colour
        if (f.form > 0 || f.def.boss) && f.alive && g.fx_gain > 0.0 {
            let c = crate::vfx::Vfx::form_color(f);
            let amb = if f.form > 0 { 1.0 } else { 0.55 };
            o.tint = crate::vfx::awakened_tint(c, amb);
            let pulse = (0.38 + 0.14 * (m.game_time as f32 * 0.3).sin()) * amb;
            for (dx, dy) in [(-1.8, 0.0), (1.8, 0.0), (0.0, -1.8), (0.0, 1.8)] {
                Self::draw_sprite(
                    g,
                    m,
                    f.sprite_def(),
                    fr,
                    x + dx,
                    f.pos.y + f.lane + dy,
                    f.facing,
                    f.lscl,
                    extra,
                    &DrawOpts {
                        angle: angle_extra,
                        add: true,
                        alpha: pulse,
                        tint: Color::new(c[0], c[1], c[2], 1.0),
                        ..Default::default()
                    },
                    shx,
                    shy,
                );
            }
        }
        // the fallen fighter loses its colour once the round is decided (the match-deciding defeat even more)
        if !f.alive && m.round_state >= 3 {
            let k = if f.state_no == 5193 { 0.52 } else { 0.76 };
            o.tint = Color::new(k, k, k * 1.06, 1.0);
        }
        // owner of an active super: pulsing golden outline glow (sprite re-drawn additively around itself)
        if m.pause
            .as_ref()
            .is_some_and(|p| p.is_super && (p.by == f.id || p.by == f.root))
        {
            let pulse = 0.55 + 0.35 * (m.game_time as f32 * 0.35).sin();
            for (dx, dy) in [
                (-1.6, 0.0),
                (1.6, 0.0),
                (0.0, -1.6),
                (0.0, 1.6),
                (-1.2, -1.2),
                (1.2, 1.2),
                (-1.2, 1.2),
                (1.2, -1.2),
            ] {
                Self::draw_sprite(
                    g,
                    m,
                    f.sprite_def(),
                    fr,
                    x + dx,
                    f.pos.y + f.lane + dy,
                    f.facing,
                    f.lscl,
                    extra,
                    &DrawOpts {
                        angle: angle_extra,
                        add: true,
                        alpha: pulse * 0.28,
                        tint: Color::new(1.0, 0.8, 0.3, 1.0),
                        ..Default::default()
                    },
                    shx,
                    shy,
                );
            }
        }
        let sq = self.squash.get(fi).copied().unwrap_or([1.0, 1.0]);
        let ds = [extra[0] * sq[0], extra[1] * sq[1]];
        o.angle += angle_extra;
        rim::draw(g, m, f, fr, x, ds, &o, shx, shy);
        Self::draw_sprite(
            g,
            m,
            f.sprite_def(),
            fr,
            x,
            f.pos.y + f.lane + f.draw_offset.y,
            f.facing,
            f.lscl,
            ds,
            &o,
            shx,
            shy,
        );
    }

    fn draw_stage(&mut self, g: &mut Gfx, m: &Match, st: &Stage, front: bool, shx: f32, shy: f32) {
        if m.global_asserts
            & if front {
                ume_engine::flags::gsf::NOFG
            } else {
                ume_engine::flags::gsf::NOBG
            }
            != 0
        {
            return;
        }
        let s = g.view_scale;
        match &st.art {
            StageArt::Procedural { back, tint, .. } => {
                let animated = self.fx.active() && crate::lite::backdrop();
                let cx = Ctx::new(g, m, back, shx, shy);
                let draw_layer = |g: &mut Gfx, l: &crate::stages::Layer| {
                    if l.dynamic {
                        return;
                    }
                    // zoomed-out field (big teams): layers scale about the ground line so the backdrop still fills the wider view
                    let z = m.zoom;
                    let x = m.view_w / 2.0 - l.w * z / 2.0 - m.camera.x * l.delta * z + shx;
                    let mut y =
                        m.stage.zoffset + (l.y + l.trim - m.camera.y * l.dy - 205.0) * z + shy;
                    let mut h = (l.h - l.trim) * z;
                    // the sky (first layer) stretches up to the top edge
                    let gap = y - m.sky_lift;
                    if std::ptr::eq(l, &back[0]) && gap > 0.0 {
                        h += gap;
                        y -= gap;
                    }
                    let t = g.texture(&l.image, false);
                    draw_texture_ex(
                        &t,
                        g.ox + x * s,
                        g.oy + y * s,
                        WHITE,
                        DrawTextureParams {
                            dest_size: Some(vec2(l.w * z * s, h * s)),
                            ..Default::default()
                        },
                    );
                };
                if !front {
                    for (i, l) in back.iter().enumerate().filter(|(_, l)| !l.front) {
                        draw_layer(g, l);
                        if animated {
                            self.fx.draw_layer(i, &cx, g, m);
                        }
                    }
                } else {
                    let w = m.view_w + 40.0;
                    for p in self.particles.iter_mut() {
                        if m.pause.is_none() {
                            p.x += p.vx;
                            p.y += p.vy;
                            if p.y > m.view_h + 5.0 {
                                p.y = -5.0;
                            }
                            if p.y < -10.0 {
                                p.y = m.view_h + 5.0;
                            }
                        }
                        let px = ((p.x - m.camera.x * 0.9) % w + w) % w - 20.0;
                        draw_circle(
                            g.ox + px * s,
                            g.oy + p.y * s,
                            p.s * s,
                            Color::from_rgba(p.c[0], p.c[1], p.c[2], (p.a * 255.0) as u8),
                        );
                    }
                    for l in back.iter().filter(|l| l.front) {
                        draw_layer(g, l);
                    }
                    if animated {
                        self.fx.draw_front(&cx, g);
                    }
                    if let Some(t) = tint {
                        draw_rectangle(
                            g.ox,
                            g.oy,
                            m.view_w * s,
                            m.view_h * s,
                            Color::new(t[0], t[1], t[2], t[3]),
                        );
                    }
                }
            }
            StageArt::Illustrated {
                image,
                frames,
                ambience,
                span,
            } => {
                let ground = m.stage.zoffset - m.camera.y;
                let top_ground = m.stage.zoffset - m.stage.bound_high.min(0.0);
                let bottom_ground = m.stage.zoffset - m.stage.bound_low.max(0.0);
                let h = (top_ground / 0.85)
                    .max((m.view_h - bottom_ground) / 0.15)
                    .max(m.view_h);
                let (h, w, x) = crate::stages::illustration_layout(
                    *span,
                    image.w as f32 / image.h as f32,
                    h,
                    m.view_w,
                    m.camera.x,
                    m.stage.bound_left.abs().max(m.stage.bound_right.abs()),
                );
                let rect = ImageRect {
                    x: x + shx,
                    y: ground - h * 0.85 + shy,
                    w,
                    h,
                    view_w: m.view_w,
                    view_h: m.view_h,
                    cam_x: m.camera.x,
                };
                if front {
                    self.fx.draw_illustrated(g, m, true, shx, shy);
                    return if *span > 0.0 {
                    } else {
                        draw_profile(
                            ambience,
                            rect,
                            s,
                            (g.ox, g.oy),
                            m.bg_time as i32,
                            g.fx_gain,
                            true,
                        )
                    };
                }
                let (bx, by, bw, bh) = (g.ox + rect.x * s, g.oy + rect.y * s, w * s, h * s);
                let live = st.kind == StageKind::Airport
                    && crate::lite::backdrop()
                    && crate::model3d::airport_backdrop(m.bg_time, bx, by, bw, bh);
                if !live {
                    g.draw_backdrop(image, frames, *span, m.bg_time as usize, bx, by, bw, bh);
                }
                if !live && *span <= 0.0 {
                    g.draw_floor_scroll(
                        image,
                        frames,
                        m.bg_time as usize,
                        &floor_scroll::FloorView {
                            rect: (bx, by, bw, bh),
                            floor: ambience.floor,
                            cam_px: m.camera.x * s,
                            reach_px: m.stage.bound_left.abs().max(m.stage.bound_right.abs()) * s,
                            clip: (g.ox, g.ox + m.view_w * s),
                        },
                    );
                }
                self.fx.draw_illustrated(g, m, false, shx, shy);
                if *span <= 0.0 {
                    draw_profile(
                        ambience,
                        rect,
                        s,
                        (g.ox, g.oy),
                        m.bg_time as i32,
                        g.fx_gain,
                        false,
                    );
                }
            }
            StageArt::Mugen(bg) => {
                mugen_layers::draw_mugen_stage(g, m, bg, front, shx, shy, &mut self.sky)
            }
        }
    }

    fn draw_props(&self, g: &mut Gfx, m: &Match, stage: &Stage, front: bool) {
        let resting = g.oy;
        g.oy += m.sky_lift * g.view_scale;
        crate::stageprops::draw(
            g,
            stage.kind,
            front,
            m.camera.x,
            (m.view_w, m.view_h),
            m.game_time as f32 / 60.0,
        );
        g.oy = resting;
    }

    fn draw_debug(&self, g: &Gfx, m: &Match) {
        self.draw_debug_world(g, m);
    }
}
