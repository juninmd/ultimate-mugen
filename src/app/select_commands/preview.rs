use super::*;
use crate::app::pause::labels;
use crate::app::pause::{accent, frame_line};
use crate::i18n::tr3;
use crate::ui::hex;
use std::sync::Arc;
use ume_engine::chardef::{Animation, CharDef, MoveInfo};
use ume_engine::move_class::MoveCategory;
use ume_engine::move_order::MoveSections;
use ume_engine::move_preview::preview_anim;

const PREVIEW: (f32, f32, f32, f32) = (848.0, 150.0, 300.0, 468.0);
const STAGE: (f32, f32, f32, f32) = (860.0, 184.0, 276.0, 286.0);

pub(super) fn draw(
    app: &mut App,
    sheet: Sheet,
    def: Option<&Arc<CharDef>>,
    sections: Option<&MoveSections>,
) {
    let (px, py, pw, ph) = PREVIEW;
    let bg = Color::new(0.03, 0.02, 0.07, 0.82);
    app.ui.rect(px, py, pw, ph, bg);
    let edge = alpha(hex(GOLD), 0.5);
    app.ui.rect_lines(px, py, pw, ph, 2.0, edge);
    let label = tr3("PRÉVIA", "PREVIEW", "VISTA PREVIA");
    put(&app.ui, label, px + 14.0, py + 22.0, 13.0, hex(MUTED));
    let chosen = sections.and_then(|s| chosen_move(s, sheet.move_cur));
    let anim = def.zip(chosen).and_then(|(d, mv)| preview_anim(d, mv));
    if let Some(anim) = &anim {
        let line = frame_line(anim);
        right(&app.ui, &line, px + pw - 14.0, py + 22.0, 10.0, hex(GOLD));
    }
    let (sx, sy, sw, sh) = STAGE;
    let stage = Color::new(0.0, 0.0, 0.0, 0.34);
    app.ui.rect(sx, sy, sw, sh, stage);
    let rim = Color::new(1.0, 1.0, 1.0, 0.14);
    app.ui.rect_lines(sx, sy, sw, sh, 1.0, rim);
    draw_stage_art(app, sheet, def, &anim);
    draw_info(app, sheet, sections, chosen, (px, py, pw));
}

fn chosen_move<'a>(sections: &'a MoveSections<'a>, cur: usize) -> Option<&'a MoveInfo> {
    if cur < sections.physical.len() {
        sections.physical.get(cur).copied()
    } else {
        sections.energy.get(cur - sections.physical.len()).copied()
    }
}

fn draw_stage_art(
    app: &mut App,
    sheet: Sheet,
    def: Option<&Arc<CharDef>>,
    anim: &Option<Animation>,
) {
    let (sx, sy, sw, sh) = STAGE;
    let (cx, bottom) = (sx + sw / 2.0, sy + sh - 14.0);
    let (fw, fh) = (sw - 16.0, sh - 28.0);
    app.ui_clip(sx, sy, sw, sh, |app| match def {
        Some(d) => {
            let id = anim.as_ref().map_or(0, |a| a.id);
            app.draw_char_fit(d, id, sheet.age, cx, bottom, fw, fh, false);
        }
        None => {
            let portrait = app.reg.chars[sheet.idx].cached_tile_portrait(1).flatten();
            if let Some(sprite) = portrait {
                app.hero_portrait(&sprite, cx, bottom, vec2(fw, fh));
            } else {
                let msg = tr3("CARREGANDO...", "LOADING...", "CARGANDO...");
                cplain(&app.ui, msg, cx, sy + sh / 2.0, 16.0, hex(MUTED));
            }
        }
    });
}

fn draw_info(
    app: &App,
    sheet: Sheet,
    sections: Option<&MoveSections>,
    chosen: Option<&MoveInfo>,
    (px, py, pw): (f32, f32, f32),
) {
    let Some(mv) = chosen else {
        let empty = sections.is_some_and(|s| s.playable_len() == 0);
        let msg = if empty {
            tr3(
                "Sem golpes para mostrar",
                "No moves to show",
                "Sin movimientos que mostrar",
            )
        } else {
            tr3(
                "Carregando lista...",
                "Loading moves...",
                "Cargando lista...",
            )
        };
        cplain(&app.ui, msg, px + pw / 2.0, py + 520.0, 15.0, hex(MUTED));
        return;
    };
    let shown = crate::i18n::fighter_lines::shown(&mv.name);
    let size = app.fit_size(shown, 18.0, 12.0, pw - 28.0);
    let name = app.fit_label(shown, size, pw - 28.0);
    put(&app.ui, &name, px + 14.0, py + 344.0, size, hex(LIGHT));
    let description = crate::i18n::fighter_lines::shown(&mv.description);
    if !description.is_empty() {
        let line = labels::truncate_to(description, pw - 28.0, &|s| app.ui.measure(s, 12.0, false));
        plain(&app.ui, &line, px + 14.0, py + 364.0, 12.0, hex(MUTED));
    }
    let cost = labels::cost_badge(mv);
    let tw = app.ui.measure(&cost, 13.0, true) + 20.0;
    let (ink, wash) = cost_colors(mv);
    app.ui.rect(px + 14.0, py + 380.0, tw, 24.0, wash);
    center(&app.ui, &cost, px + 14.0 + tw / 2.0, py + 397.0, 13.0, ink);
    let physical = sections.map_or(0, |s| s.physical.len());
    let cat = if sheet.move_cur < physical {
        MoveCategory::Physical
    } else {
        MoveCategory::Energy
    };
    let label = category_label(cat);
    let cw = app.ui.measure(label, 12.0, true) + 18.0;
    let x = px + pw - 14.0 - cw;
    let back = Color::new(0.0, 0.0, 0.0, 0.28);
    app.ui.rect(x, py + 380.0, cw, 24.0, back);
    center(
        &app.ui,
        label,
        x + cw / 2.0,
        py + 396.0,
        12.0,
        hex(accent(cat)),
    );
}

fn category_label(category: MoveCategory) -> &'static str {
    if category == MoveCategory::Physical {
        tr3("FÍSICO", "PHYSICAL", "FÍSICO")
    } else {
        tr3("ENERGIA", "ENERGY", "ENERGÍA")
    }
}

fn cost_colors(mv: &MoveInfo) -> (Color, Color) {
    if mv.cost <= 0.0 {
        (hex(MUTED), Color::new(1.0, 1.0, 1.0, 0.06))
    } else if labels::is_bar_cost(mv) {
        (hex(GOLD), Color::new(1.0, 0.8, 0.2, 0.2))
    } else {
        (hex("#5ee8ff"), Color::new(0.37, 0.91, 1.0, 0.16))
    }
}
