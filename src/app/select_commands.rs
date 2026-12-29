use super::*;
use crate::i18n::tr3;
use crate::ui::Ui;
use std::cell::Cell;
use ume_engine::chardef::CharDef;
use ume_engine::move_class::MoveCategory;
use ume_engine::move_order::organize;

mod card;
mod preview;
pub(super) const CHIP: (f32, f32, f32) = (510.0, 268.0, 190.0);
pub(super) const LIST_X: f32 = 92.0;
pub(super) const LIST_W: f32 = 728.0;
pub(super) const LIST_TOP: f32 = 172.0;
pub(super) const ROW_H: f32 = 40.0;
pub(super) const ROWS: usize = 10;
pub(super) const CLOSE: (f32, f32, f32, f32) = (1114.0, 48.0, 46.0, 28.0);
const GOLD: &str = "#ffcc33";
const MUTED: &str = "#a49cc0";
const LIGHT: &str = "#f2eeff";
#[derive(Clone, Copy)]
pub(super) struct Sheet {
    pub(super) idx: usize,
    pub(super) move_cur: usize,
    pub(super) age: f32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DisplayRow {
    Header(MoveCategory, usize),
    Move(usize, MoveCategory),
}
thread_local! {
    static SHEET: Cell<Option<Sheet>> = const { Cell::new(None) };
}
pub(super) fn put(ui: &Ui, s: &str, x: f32, y: f32, size: f32, c: Color) {
    ui.text(s, x, y, size, c, Align::Left, true);
}
pub(super) fn plain(ui: &Ui, s: &str, x: f32, y: f32, size: f32, c: Color) {
    ui.text(s, x, y, size, c, Align::Left, false);
}
pub(super) fn right(ui: &Ui, s: &str, x: f32, y: f32, size: f32, c: Color) {
    ui.text(s, x, y, size, c, Align::Right, true);
}
pub(super) fn center(ui: &Ui, s: &str, x: f32, y: f32, size: f32, c: Color) {
    ui.text(s, x, y, size, c, Align::Center, true);
}
pub(super) fn cplain(ui: &Ui, s: &str, x: f32, y: f32, size: f32, c: Color) {
    ui.text(s, x, y, size, c, Align::Center, false);
}
pub(super) fn clamp_move(cur: usize, count: usize) -> usize {
    if count == 0 {
        0
    } else {
        cur.min(count - 1)
    }
}
pub(super) fn step_move(cur: usize, by: isize, count: usize) -> usize {
    if count == 0 {
        return 0;
    }
    ((clamp_move(cur, count) as isize + by).rem_euclid(count as isize)) as usize
}
pub(super) fn visible_window(count: usize, cur: usize, rows: usize) -> (usize, usize) {
    let rows = rows.max(1);
    if count == 0 {
        return (0, 0);
    }
    let cur = clamp_move(cur, count);
    let start = if cur >= rows {
        (cur + 1 - rows).min(count.saturating_sub(rows))
    } else {
        0
    };
    (start, (start + rows).min(count))
}
pub(super) fn display_rows(physical: usize, energy: usize) -> Vec<DisplayRow> {
    let mut rows = Vec::new();
    if physical > 0 {
        rows.push(DisplayRow::Header(MoveCategory::Physical, physical));
        rows.extend((0..physical).map(|i| DisplayRow::Move(i, MoveCategory::Physical)));
    }
    if energy > 0 {
        rows.push(DisplayRow::Header(MoveCategory::Energy, energy));
        rows.extend((0..energy).map(|i| DisplayRow::Move(physical + i, MoveCategory::Energy)));
    }
    rows
}
pub(super) fn selected_row(physical: usize, energy: usize, cur: usize) -> Option<usize> {
    if cur >= physical + energy {
        return None;
    }
    if cur < physical {
        Some(if physical > 0 { 1 + cur } else { cur })
    } else {
        let block = if physical > 0 { 1 + physical } else { 0 };
        Some(1 + block + (cur - physical))
    }
}
pub(super) fn row_rect(slot: usize) -> (f32, f32, f32, f32) {
    (LIST_X, LIST_TOP + slot as f32 * ROW_H, LIST_W, ROW_H)
}
fn leaves(key_l: bool, escape: bool, back: bool) -> bool {
    key_l || escape || back
}
fn counts(def: &CharDef) -> (usize, usize) {
    let s = organize(def, &def.movelist);
    (s.physical.len(), s.energy.len())
}
impl App {
    pub(super) fn commands_chip(&mut self) {
        let Screen::Select { cur, picking, .. } = self.screen else {
            return;
        };
        let title = tr3("COMANDOS", "COMMANDS", "COMANDOS");
        let label = format!("{}{}", self.key_tag("L"), title);
        let clicked = self.select_chip_w(CHIP.0, CHIP.1, CHIP.2, &label, false);
        if !clicked && !is_key_pressed(KeyCode::L) {
            return;
        }
        self.open_commands(cur[picking.min(1)]);
        self.audio.sfx("select");
    }
    pub(crate) fn open_commands(&mut self, idx: usize) {
        let sheet = Sheet {
            idx,
            move_cur: 0,
            age: 0.0,
        };
        SHEET.with(|slot| slot.set(Some(sheet)));
    }
    pub(crate) fn commands_highlight(&mut self, move_cur: usize) {
        SHEET.with(|slot| {
            let Some(mut sheet) = slot.get() else { return };
            sheet.move_cur = move_cur;
            slot.set(Some(sheet));
        });
    }
    pub(crate) fn commands_energy_start(&self) -> Option<usize> {
        let sheet = SHEET.with(Cell::get)?;
        let def = self.reg.chars.get(sheet.idx)?.peek(1)?;
        let (physical, energy) = counts(&def);
        (energy > 0).then_some(physical)
    }
    pub(super) fn commands_page(&mut self) -> bool {
        let Some(mut sheet) = SHEET.with(Cell::get) else {
            return false;
        };
        let dt = get_frame_time();
        sheet.age += dt;
        let l = is_key_pressed(KeyCode::L);
        let esc = is_key_pressed(KeyCode::Escape);
        let close = self.clicked_rect(CLOSE.0, CLOSE.1, CLOSE.2, CLOSE.3);
        let leave = leaves(l, esc, self.c.pressed(nav::BACK)) || close;
        let choose = self.c.pressed(nav::OK | nav::START);
        if leave || choose {
            SHEET.with(|slot| slot.set(None));
            self.audio.sfx(if choose { "confirm" } else { "select" });
            self.sel_row = 0;
            if choose {
                if let Screen::Select { cur, picking, .. } = &mut self.screen {
                    cur[(*picking).min(1)] = sheet.idx;
                }
            }
            return true;
        }
        let def = self.reg.chars.get(sheet.idx).and_then(|e| e.stream_full(1));
        let (physical, energy) = def.as_deref().map_or((0, 0), counts);
        let count = physical + energy;
        let before = sheet.move_cur;
        let mut cur = clamp_move(sheet.move_cur, count);
        let mut by = i32::from(self.c.pressed(nav::DOWN)) - i32::from(self.c.pressed(nav::UP));
        let wheel = mouse_wheel().1;
        by += i32::from(wheel < 0.0) - i32::from(wheel > 0.0);
        if by != 0 {
            cur = step_move(cur, by as isize, count);
        }
        let rows = display_rows(physical, energy);
        let sel = selected_row(physical, energy, cur).unwrap_or(0);
        let (start, end) = visible_window(rows.len(), sel, ROWS);
        for (slot, row) in rows.iter().enumerate().take(end).skip(start) {
            let (x, y, w, h) = row_rect(slot - start);
            if let (true, DisplayRow::Move(index, _)) = (self.clicked_rect(x, y, w, h), row) {
                cur = *index;
            }
        }
        sheet.move_cur = cur;
        if cur != before {
            self.audio.sfx("select");
        }
        self.sel_dwell += dt;
        self.reg.reap_streams();
        {
            let entry = &self.reg.chars[sheet.idx];
            #[cfg(target_arch = "wasm32")]
            if self.sel_dwell >= 0.25 {
                let _ = crate::web_sprites::ready(entry);
            }
            let ready = !entry.preview_in_use(1) && !entry.broken.get() && entry.tile_art_ready();
            if self.sel_dwell >= 0.12 && ready {
                entry.stream_preview(1);
            }
        }
        self.select_backdrop(sheet.idx);
        let dim = Color::new(0.02, 0.01, 0.06, 0.72);
        crate::wide_art::veil(dim);
        let sections = def.as_deref().map(|d| organize(d, &d.movelist));
        card::draw(self, sheet, def.as_ref(), sections.as_ref());
        SHEET.with(|slot| slot.set(Some(sheet)));
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cursor_and_window_cover_empty_single_and_many() {
        let c = clamp_move;
        let s = step_move;
        assert_eq!((c(4, 0), c(9, 1), c(9, 5)), (0, 0, 4));
        assert_eq!((s(7, 1, 0), s(0, -1, 4), s(3, 1, 4)), (0, 3, 0));
        assert_eq!(visible_window(0, 5, 4), (0, 0));
        assert_eq!(visible_window(1, 0, 4), (0, 1));
        assert_eq!(visible_window(10, 0, 4), (0, 4));
        assert_eq!(visible_window(10, 4, 4), (1, 5));
        assert_eq!(visible_window(10, 9, 4), (6, 10));
    }
    #[test]
    fn sections_map_moves_and_empty_movelists_stay_safe() {
        let rows = display_rows(2, 1);
        assert_eq!(rows.len(), 5);
        assert_eq!(rows[0], DisplayRow::Header(MoveCategory::Physical, 2));
        assert_eq!(rows[3], DisplayRow::Header(MoveCategory::Energy, 1));
        assert_eq!(selected_row(2, 1, 0), Some(1));
        assert_eq!(selected_row(2, 1, 2), Some(4));
        assert_eq!(selected_row(2, 1, 3), None);
        assert_eq!(selected_row(0, 2, 0), Some(1));
        let empty = CharDef::empty("probe");
        let (p, e) = counts(&empty);
        assert_eq!(display_rows(p, e).len(), 0);
        assert_eq!(selected_row(0, 0, 0), None);
    }
    #[test]
    fn closing_follows_l_escape_or_back() {
        assert!(leaves(true, false, false));
        assert!(leaves(false, true, false));
        assert!(leaves(false, false, true));
        assert!(!leaves(false, false, false));
    }
}
