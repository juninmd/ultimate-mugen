use super::draw_chrome::{INK, MUTED};
use super::labels::{cost_badge, is_bar_cost};
use super::layout::{Layout, Rect};
use super::skin::{clip, fade, glass, pill, unclip};
use crate::app::*;
use crate::ui::hex;
use ume_engine::chardef::{AnimFrame, Animation, CharDef, MoveInfo};
use ume_engine::move_class::{category, MoveCategory};
use ume_engine::move_preview::{frame_at, preview_anim};

fn extent(def: &CharDef, fr: &AnimFrame) -> Option<[f32; 4]> {
    let spr = def.sprites.get(&(fr.group, fr.index))?;
    let (kx, ky) = (
        spr.scale * def.scale_x * fr.xscale,
        spr.scale * def.scale_y * fr.yscale,
    );
    let (w, h) = (spr.width * kx, spr.height * ky);
    let left = if fr.flip_h {
        -(spr.width - spr.axis_x) * kx
    } else {
        -spr.axis_x * kx
    };
    let x0 = fr.x * def.scale_x + left;
    let y0 = fr.y * def.scale_y - spr.axis_y * ky;
    Some([x0, y0, x0 + w, y0 + h])
}

fn union(def: &CharDef, frames: &[AnimFrame]) -> Option<[f32; 4]> {
    frames.iter().filter_map(|f| extent(def, f)).reduce(|a, b| {
        [
            a[0].min(b[0]),
            a[1].min(b[1]),
            a[2].max(b[2]),
            a[3].max(b[3]),
        ]
    })
}

pub(crate) fn frame_line(anim: &Animation) -> String {
    let fd = crate::hud::training_data::anim_frame_data(anim);
    if fd.active > 0 {
        format!(
            "S {} · A {} · R {} · T {}",
            fd.startup, fd.active, fd.recovery, fd.total
        )
    } else {
        format!("T {}", fd.total)
    }
}

fn category_label(category: MoveCategory) -> &'static str {
    match category {
        MoveCategory::Physical => crate::i18n::tr3("FÍSICO", "PHYSICAL", "FÍSICO"),
        MoveCategory::Energy => crate::i18n::tr3("ENERGIA", "ENERGY", "ENERGÍA"),
    }
}

impl App {
    pub(super) fn pause_move_preview(
        &mut self,
        lay: &Layout,
        def: &CharDef,
        mv: Option<&MoveInfo>,
        a: f32,
    ) {
        let card = lay.preview;
        let f = lay.font;
        glass(&self.ui, card, 14.0, [0.1, 0.2, 0.5], a);
        let ui = &self.ui;
        let heading = fade(hex(MUTED), a);
        ui.text(
            crate::i18n::tr3("PRÉVIA", "PREVIEW", "VISTA PREVIA"),
            card.x + 18.0,
            card.y + 26.0 * f,
            14.0 * f,
            heading,
            Align::Left,
            true,
        );
        let Some(mv) = mv else { return };
        let anim = preview_anim(def, mv);
        if let Some(anim) = &anim {
            ui.text(
                &frame_line(anim),
                card.right() - 18.0,
                card.y + 26.0 * f,
                12.0 * f,
                fade(hex("#ffcc33"), a),
                Align::Right,
                true,
            );
        }
        let idx = self.pause.move_cur;
        if self.pause.preview.0 != idx {
            self.pause.preview = (idx, 0.0);
        }
        let stage = Rect::new(
            card.x + 12.0,
            card.y + 40.0 * f,
            card.w - 24.0,
            card.h - 40.0 * f - 78.0 * f,
        );
        pill(
            ui,
            stage,
            10.0,
            fade(Color::new(0.0, 0.0, 0.0, 0.34), a),
            fade(Color::new(0.0, 0.0, 0.0, 0.18), a),
            Some(fade(Color::new(1.0, 1.0, 1.0, 0.14), a)),
        );
        if crate::model3d::is_3d(&def.id) {
            self.draw_move_3d(def, mv, stage);
            self.pause_move_footer(card, f, mv, a, category(def, mv));
            return;
        }
        match &anim {
            Some(anim) => {
                let ticks = (self.pause.preview.1 * 60.0) as u32;
                let fr = &anim.frames[frame_at(anim, ticks)];
                self.draw_preview_frame(def, &anim.frames, fr, stage, a);
            }
            None => {
                ui.text(
                    crate::i18n::tr3("Sem previa", "No preview", "Sin vista previa"),
                    stage.x + stage.w / 2.0,
                    stage.y + stage.h / 2.0,
                    16.0 * f,
                    heading,
                    Align::Center,
                    false,
                );
            }
        }
        self.pause_move_footer(card, f, mv, a, category(def, mv));
    }

    fn draw_move_3d(&mut self, def: &CharDef, mv: &MoveInfo, stage: Rect) {
        let ticks = (self.pause.preview.1 * 60.0) as i32;
        let anim = ume_engine::move_preview::anim_id(def, mv).unwrap_or(0);
        let pad = 10.0;
        let (cx, bottom) = (stage.x + stage.w / 2.0, stage.bottom() - pad - 6.0);
        clip(&self.ui, stage);
        crate::model3d::draw_move_loop(
            &def.id,
            anim,
            ticks,
            self.ui.x(cx),
            self.ui.y(bottom),
            (stage.h - pad * 2.0) * self.ui.s,
        );
        unclip();
    }

    fn pause_move_footer(&self, card: Rect, f: f32, mv: &MoveInfo, a: f32, category: MoveCategory) {
        let ui = &self.ui;
        let name = crate::i18n::fighter_lines::shown(&mv.name);
        ui.text(
            name,
            card.x + 18.0,
            card.bottom() - 40.0 * f,
            18.0 * f,
            fade(hex(INK), a),
            Align::Left,
            false,
        );
        let description = crate::i18n::fighter_lines::shown(&mv.description);
        if !description.is_empty() {
            let text = super::labels::truncate_to(description, card.w - 36.0, &|s| {
                ui.measure(s, 12.0 * f, false)
            });
            ui.text(
                &text,
                card.x + 18.0,
                card.bottom() - 56.0 * f,
                12.0 * f,
                fade(hex(MUTED), a),
                Align::Left,
                false,
            );
        }
        let cost = cost_badge(mv);
        let tw = ui.measure(&cost, 15.0 * f, true) + 22.0;
        let pr = Rect::new(card.x + 18.0, card.bottom() - 32.0 * f, tw, 24.0 * f);
        let (ink, wash) = if mv.cost <= 0.0 {
            (hex(MUTED), Color::new(1.0, 1.0, 1.0, 0.06))
        } else {
            super::glide::cost_colors(is_bar_cost(mv))
        };
        pill(
            ui,
            pr,
            12.0,
            fade(wash, a),
            fade(Color::new(0.0, 0.0, 0.0, 0.35), a),
            Some(fade(ink, 0.8 * a)),
        );
        ui.text(
            &cost,
            pr.x + tw / 2.0,
            pr.y + 17.0 * f,
            15.0 * f,
            fade(ink, a),
            Align::Center,
            true,
        );
        let label = category_label(category);
        let cw = ui.measure(label, 13.0 * f, true) + 20.0;
        let cr = Rect::new(
            card.right() - 18.0 - cw,
            card.bottom() - 32.0 * f,
            cw,
            24.0 * f,
        );
        let col = match category {
            MoveCategory::Physical => "#5ee8ff",
            MoveCategory::Energy => "#ffcc33",
        };
        pill(
            ui,
            cr,
            12.0,
            fade(Color::new(0.0, 0.0, 0.0, 0.25), a),
            fade(Color::new(0.0, 0.0, 0.0, 0.15), a),
            Some(fade(hex(col), 0.7 * a)),
        );
        ui.text(
            label,
            cr.x + cw / 2.0,
            cr.y + 16.0 * f,
            13.0 * f,
            fade(hex(col), a),
            Align::Center,
            true,
        );
    }

    pub(in crate::app) fn draw_move_loop(
        &mut self,
        def: &CharDef,
        mv: &MoveInfo,
        ticks: u32,
        area: (f32, f32, f32, f32),
    ) -> bool {
        let Some(anim) = preview_anim(def, mv) else {
            return false;
        };
        let fr = &anim.frames[frame_at(&anim, ticks)];
        self.draw_preview_frame(
            def,
            &anim.frames,
            fr,
            Rect::new(area.0, area.1, area.2, area.3),
            1.0,
        );
        true
    }

    fn draw_preview_frame(
        &mut self,
        def: &CharDef,
        frames: &[AnimFrame],
        fr: &AnimFrame,
        stage: Rect,
        a: f32,
    ) {
        let Some(b) = union(def, frames) else { return };
        let Some(spr) = def.sprites.get(&(fr.group, fr.index)) else {
            return;
        };
        let (bw, bh) = ((b[2] - b[0]).max(1.0), (b[3] - b[1]).max(1.0));
        let pad = 12.0;
        let fit = ((stage.w - pad * 2.0) / bw)
            .min((stage.h - pad * 2.0) / bh)
            .min(1.6);
        let (cx, cy) = (
            stage.x + stage.w / 2.0 - (b[0] + b[2]) / 2.0 * fit,
            stage.y + stage.h / 2.0 - (b[1] + b[3]) / 2.0 * fit,
        );
        let Some(tex) = self.g.sprite_tex_for(def, (fr.group, fr.index), spr, &[]) else {
            return;
        };
        let s = self.ui.s;
        let (kx, ky) = (
            spr.scale * def.scale_x * fr.xscale * fit,
            spr.scale * def.scale_y * fr.yscale * fit,
        );
        let left = if fr.flip_h {
            -(spr.width - spr.axis_x) * kx
        } else {
            -spr.axis_x * kx
        };
        let x = cx + fr.x * def.scale_x * fit + left;
        let y = cy + fr.y * def.scale_y * fit - spr.axis_y * ky;
        let params = DrawTextureParams {
            dest_size: Some(vec2(spr.width * kx * s, spr.height * ky * s)),
            flip_x: fr.flip_h,
            flip_y: fr.flip_v,
            ..Default::default()
        };
        clip(&self.ui, stage);
        tex.draw(
            self.ui.x(x),
            self.ui.y(y),
            Color::new(1.0, 1.0, 1.0, a),
            params,
        );
        unclip();
    }
}

impl Layout {
    pub fn with_preview(&self) -> Layout {
        let w = if self.compact { 300.0 } else { 290.0 };
        let gap = 14.0;
        let list = Rect::new(self.list.x, self.list.y, self.list.w - w - gap, self.list.h);
        let preview = Rect::new(list.right() + gap, self.list.y, w, self.list.h);
        Layout {
            list,
            preview,
            ..self.clone()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SCALES: [f32; 5] = [0.4, 0.625, 0.73, 1.0, 2.0];

    #[test]
    fn preview_card_sits_beside_the_list_without_overlap() {
        for s in SCALES {
            let l = Layout::new(s).with_preview();
            assert!(
                !l.list.overlaps(&l.preview) && l.preview.right() <= l.panel.right(),
                "{s}"
            );
            assert!(l.preview.w >= 280.0 && l.preview.h == l.list.h, "{s}");
        }
    }

    #[test]
    fn frame_line_shows_startup_active_recovery_and_total() {
        let mk = |time, hit| AnimFrame {
            group: 0,
            index: 0,
            x: 0.0,
            y: 0.0,
            time,
            flip_h: false,
            flip_v: false,
            blend: ume_engine::chardef::Blend::None,
            alpha: None,
            xscale: 1.0,
            yscale: 1.0,
            angle: 0.0,
            clsn1: if hit {
                vec![[0.0, 0.0, 1.0, 1.0]]
            } else {
                vec![]
            },
            clsn2: vec![],
            interp: None,
        };
        let hit = Animation {
            id: 1,
            frames: vec![mk(2, false), mk(3, true), mk(4, false)],
            loop_start: 0,
            total_time: 9,
        };
        assert_eq!(frame_line(&hit), "S 3 · A 3 · R 4 · T 9");
        let idle = Animation {
            id: 2,
            frames: vec![mk(5, false)],
            loop_start: 0,
            total_time: 5,
        };
        assert_eq!(frame_line(&idle), "T 5");
    }
}
