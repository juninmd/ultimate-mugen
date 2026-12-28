use super::*;
use crate::app::pause::labels;
use crate::app::pause::{accent, frame_line};
use crate::comic::panel::Panel;
use crate::comic::INK;
use crate::i18n::tr3;
use crate::ui::hex;
use std::sync::Arc;
use ume_engine::chardef::{CharDef, MoveInfo};
use ume_engine::move_class::MoveCategory;
use ume_engine::move_order::MoveSections;
use ume_engine::move_preview::preview_anim;

const PANEL: [(f32, f32); 4] = [(74.0, 58.0), (1206.0, 46.0), (1172.0, 664.0), (42.0, 676.0)];
const NAME_X: f32 = 118.0;
const INPUT_X: f32 = 292.0;
const COST_RIGHT: f32 = 614.0;
const FRAME_X: f32 = 630.0;
const SEL: Color = Color::new(1.0, 0.8, 0.2, 0.18);
const HOV: Color = Color::new(1.0, 1.0, 1.0, 0.08);
const ROW: Color = Color::new(1.0, 1.0, 1.0, 0.035);

pub(super) fn draw(
    app: &mut App,
    sheet: Sheet,
    def: Option<&Arc<CharDef>>,
    sections: Option<&MoveSections>,
) {
    let panel = Panel::new(PANEL);
    let calm = crate::tweaks::current().reduce_motion;
    let shown = if calm {
        panel
    } else {
        panel.arriving(sheet.age, (640.0, 0.0))
    };
    shown.drop_shadow(&app.ui);
    let (top, bottom) = (hex("#1b1730"), hex("#0b0718"));
    shown.fill(&app.ui, top, bottom);
    shown.border(&app.ui, 4.0, INK);
    Panel::strip(&app.ui, (VW / 2.0, 14.0), (310.0, 42.0), hex(GOLD));
    let title = tr3("COMANDOS", "COMMANDS", "COMANDOS");
    center(&app.ui, title, VW / 2.0, 43.0, 22.0, INK);
    draw_close(app);
    draw_header(app, sheet);
    draw_list(app, sheet, def, sections);
    super::preview::draw(app, sheet, def, sections);
    draw_hint(app);
}

fn draw_close(app: &App) {
    let (x, y, w, h) = CLOSE;
    let hover = app.hover_rect(x, y, w, h);
    let tone = if hover { "#ffd94d" } else { GOLD };
    app.ui.rect(x, y, w, h, hex(tone));
    app.ui.rect_lines(x, y, w, h, 2.0, INK);
    center(&app.ui, "X", x + w / 2.0, y + h / 2.0 + 6.0, 17.0, INK);
}

fn draw_header(app: &App, sheet: Sheet) {
    let name = app
        .names_up
        .get(sheet.idx)
        .cloned()
        .unwrap_or_else(|| app.reg.chars[sheet.idx].name.to_uppercase());
    let size = app.fit_size(&name, 32.0, 16.0, 760.0);
    let label = app.fit_label(&name, size, 760.0);
    put(&app.ui, &label, 100.0, 126.0, size, hex(LIGHT));
    let label = tr3("GERAL", "OVERALL", "GENERAL");
    center(&app.ui, label, 1124.0, 94.0, 11.0, hex(MUTED));
    let rect = (1096.0, 100.0, 56.0, 34.0);
    app.rating_box(rect, app.rating(sheet.idx).overall(), 1.0);
}

fn draw_list(app: &App, sheet: Sheet, def: Option<&Arc<CharDef>>, sections: Option<&MoveSections>) {
    let head = hex(MUTED);
    let mv = tr3("GOLPE", "MOVE", "GOLPE");
    put(&app.ui, mv, NAME_X, 158.0, 13.0, head);
    let input = labels::input_heading(app.c.glyphs);
    put(&app.ui, input, INPUT_X, 158.0, 13.0, head);
    let cost = tr3("CUSTO", "COST", "COSTE");
    right(&app.ui, cost, COST_RIGHT, 158.0, 13.0, head);
    let frames = tr3("QUADROS", "FRAMES", "CUADROS");
    put(&app.ui, frames, FRAME_X, 158.0, 13.0, head);
    let Some(sections) = sections else {
        let msg = tr3(
            "Carregando lista...",
            "Loading moves...",
            "Cargando lista...",
        );
        return draw_empty(app, msg);
    };
    let (physical, energy) = (sections.physical.len(), sections.energy.len());
    let rows = display_rows(physical, energy);
    if rows.is_empty() {
        let msg = tr3(
            "Nenhuma lista de golpes disponível",
            "No move list available",
            "No hay lista de movimientos disponible",
        );
        return draw_empty(app, msg);
    }
    let sel = selected_row(physical, energy, sheet.move_cur).unwrap_or(0);
    let (start, end) = visible_window(rows.len(), sel, ROWS);
    for (slot, row) in rows.iter().enumerate().take(end).skip(start) {
        let rect = row_rect(slot - start);
        match row {
            DisplayRow::Header(c, n) => draw_section(app, *c, *n, rect),
            DisplayRow::Move(i, c) => {
                let mv = match c {
                    MoveCategory::Physical => sections.physical[*i],
                    MoveCategory::Energy => sections.energy[*i - physical],
                };
                draw_row(app, def, mv, *i == sheet.move_cur, *c, rect);
            }
        }
    }
    if rows.len() > ROWS {
        let track = ROWS as f32 * ROW_H;
        let thumb = (track * ROWS as f32 / rows.len() as f32).max(36.0);
        let frac = start as f32 / (rows.len() - ROWS).max(1) as f32;
        let x = LIST_X + LIST_W + 8.0;
        let rail = Color::new(1.0, 1.0, 1.0, 0.12);
        app.ui.rect(x, LIST_TOP, 4.0, track, rail);
        let y = LIST_TOP + (track - thumb) * frac;
        app.ui.rect(x - 1.0, y, 6.0, thumb, hex(GOLD));
    }
}

fn draw_empty(app: &App, msg: &str) {
    plain(
        &app.ui,
        msg,
        LIST_X + 20.0,
        LIST_TOP + 46.0,
        19.0,
        hex(MUTED),
    );
}

fn draw_section(app: &App, category: MoveCategory, count: usize, rect: (f32, f32, f32, f32)) {
    let (x, y, w, h) = rect;
    let col = hex(accent(category));
    app.ui.rect(x, y + 4.0, w, h - 8.0, alpha(col, 0.16));
    app.ui.rect(x + 8.0, y + 10.0, 5.0, h - 20.0, col);
    let label = if category == MoveCategory::Physical {
        tr3("FÍSICOS", "PHYSICAL", "FÍSICOS")
    } else {
        tr3("ENERGIA", "ENERGY", "ENERGÍA")
    };
    let text = format!("{label} · {count}");
    put(&app.ui, &text, x + 22.0, y + h / 2.0 + 5.0, 15.0, col);
}

fn draw_row(
    app: &App,
    def: Option<&Arc<CharDef>>,
    mv: &MoveInfo,
    on: bool,
    category: MoveCategory,
    rect: (f32, f32, f32, f32),
) {
    let ui = &app.ui;
    let (x, y, w, h) = rect;
    let mid = y + h / 2.0;
    let hover = app.hover_rect(x, y, w, h);
    let fill = if on {
        SEL
    } else if hover {
        HOV
    } else {
        ROW
    };
    ui.rect(x, y + 2.0, w, h - 4.0, fill);
    if on {
        ui.rect_lines(x, y + 2.0, w, h - 4.0, 1.5, alpha(hex(GOLD), 0.55));
    }
    ui.rect(x + 8.0, mid - 8.0, 5.0, 16.0, hex(accent(category)));
    let shown = crate::i18n::fighter_lines::shown(&mv.name);
    let name = labels::truncate_to(shown, 166.0, &|s| ui.measure(s, 17.0, false));
    plain(ui, &name, NAME_X, mid + 5.5, 17.0, hex(LIGHT));
    ui.input_icons(&mv.input, INPUT_X, mid + 9.0, 18.0, |b| app.c.face(b));
    let cost = labels::cost_badge(mv);
    let tw = ui.measure(&cost, 12.0, true) + 16.0;
    let (ink, wash) = cost_colors(mv);
    ui.rect(COST_RIGHT - tw, mid - 11.0, tw, 22.0, wash);
    center(ui, &cost, COST_RIGHT - tw / 2.0, mid + 4.5, 12.0, ink);
    if let Some(anim) = def.and_then(|d| preview_anim(d, mv)) {
        let line = frame_line(&anim);
        put(ui, &line, FRAME_X, mid + 4.5, 11.0, hex(GOLD));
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

fn draw_hint(app: &App) {
    let touch = app.c.touch.enabled;
    let hint = if touch {
        tr3(
            "Toque num golpe · ENTER usa este lutador · X fecha",
            "Tap a move · ENTER uses this fighter · X closes",
            "Toca un movimiento · ENTER usa este luchador · X cierra",
        )
    } else {
        tr3(
            "CIMA/BAIXO escolhem o golpe · ENTER usa este lutador · L/Esc fecha",
            "UP/DOWN choose the move · ENTER uses this fighter · L/Esc closes",
            "ARRIBA/ABAJO eligen el movimiento · ENTER usa este luchador · L/Esc cierra",
        )
    };
    cplain(&app.ui, hint, VW / 2.0, 700.0, 14.0, hex(MUTED));
}
