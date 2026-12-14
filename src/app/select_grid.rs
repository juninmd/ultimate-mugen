use super::*;
use crate::settings::GRID_PRESETS;

pub(crate) const GRID_W: f32 = 1200.0;
pub(crate) const GRID_GAP: f32 = 6.0;
pub(crate) const GRID_Y: f32 = 424.0;
const TILE_SIZES: [f32; 3] = [64.0, 78.0, 96.0];
const GRID_BOTTOM: f32 = 628.0;
const GRID_BOTTOM_TEAM: f32 = 590.0;

fn cols_that_fit(tile: f32) -> usize {
    ((GRID_W + GRID_GAP) / (tile + GRID_GAP)).floor().max(1.0) as usize
}

fn rows_that_fit(tile: f32, bottom: f32) -> usize {
    (((bottom - GRID_Y + GRID_GAP) / (tile + GRID_GAP)).floor() as usize).max(1)
}

impl App {
    fn grid_preset(&self) -> (&'static str, usize, usize, usize) {
        GRID_PRESETS[self.settings.grid.min(GRID_PRESETS.len() - 1)]
    }

    fn tile_side(&self) -> f32 {
        TILE_SIZES[self.settings.grid.min(TILE_SIZES.len() - 1)]
    }

    pub(crate) fn grid_tile_size(&self) -> (f32, f32) {
        let side = self.tile_side();
        (side, side)
    }

    pub(crate) fn grid_rows(&self) -> usize {
        let bottom = if self.mode.is_team() {
            GRID_BOTTOM_TEAM
        } else {
            GRID_BOTTOM
        };
        rows_that_fit(self.tile_side(), bottom)
    }

    pub(crate) fn grid_cols(&self, count: usize) -> usize {
        cols_that_fit(self.tile_side()).min(count.max(1))
    }

    pub(crate) fn grid_label(&self) -> &'static str {
        self.grid_preset().0
    }

    pub(crate) fn cycle_grid(&mut self) {
        self.settings.grid = (self.settings.grid + 1) % GRID_PRESETS.len();
        self.settings.save();
        self.audio.sfx("select");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roster_strip_fits_under_the_hero_area() {
        for tile in TILE_SIZES {
            let cols = cols_that_fit(tile);
            assert!(cols as f32 * tile + (cols - 1) as f32 * GRID_GAP <= GRID_W);
            assert!(rows_that_fit(tile, GRID_BOTTOM) >= 2);
            assert!(
                GRID_Y + rows_that_fit(tile, GRID_BOTTOM) as f32 * (tile + GRID_GAP) - GRID_GAP
                    <= GRID_BOTTOM
            );
        }
        assert!(cols_that_fit(78.0) >= 14);
    }
}
