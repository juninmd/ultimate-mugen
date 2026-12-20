use super::BACKDROP_DELTA;

pub const FEET_LINE: f32 = 0.85;
pub const FLOOR_EDGE_DELTA: f32 = 0.85;
pub const NEAR_DELTA_CAP: f32 = 1.15;
const NEAREST_TOP: f32 = FEET_LINE - 0.02;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FloorBand {
    pub v0: f32,
    pub v1: f32,
    pub delta: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct RowFrame {
    pub center: f32,
    pub base_w: f32,
    pub clip: (f32, f32),
    pub reach: f32,
    pub cam: f32,
}

pub fn delta(floor: f32, v: f32) -> f32 {
    let top = floor.min(NEAREST_TOP);
    if v < top {
        return BACKDROP_DELTA;
    }
    (FLOOR_EDGE_DELTA + (v - top) / (FEET_LINE - top) * (1.0 - FLOOR_EDGE_DELTA))
        .min(NEAR_DELTA_CAP)
}

pub fn bands(floor: f32, source_h: u32, rows_per_band: u32) -> impl Iterator<Item = FloorBand> {
    let top = floor.min(NEAREST_TOP);
    let first = (top * source_h as f32).ceil() as u32;
    let step = rows_per_band.max(1);
    let h = source_h.max(1) as f32;
    (first..source_h).step_by(step as usize).map(move |row| {
        let end = (row + step).min(source_h);
        let (v0, v1) = (row as f32 / h, end as f32 / h);
        FloorBand {
            v0,
            v1,
            delta: delta(top, (v0 + v1) * 0.5),
        }
    })
}

pub fn row_span(delta: f32, f: &RowFrame) -> (f32, f32) {
    let width = f.base_w.max(f.clip.1 - f.clip.0 + 2.0 * f.reach * delta);
    (
        f.center - (delta - BACKDROP_DELTA) * f.cam - width * 0.5,
        width,
    )
}

pub fn copies(left: f32, width: f32, clip: (f32, f32)) -> impl Iterator<Item = (f32, bool)> {
    let w = width.max(1.0);
    let first = ((clip.0 - left) / w).floor() as i32;
    let last = ((clip.1 - left) / w).ceil() as i32 - 1;
    (first..=last).map(move |k| (left + k as f32 * w, k.rem_euclid(2) == 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(cam: f32) -> RowFrame {
        RowFrame {
            center: 213.0 - cam * BACKDROP_DELTA,
            base_w: 725.0,
            clip: (0.0, 426.0),
            reach: 680.0,
            cam,
        }
    }

    #[test]
    fn floor_layer_moves_with_the_fighters_while_the_far_scenery_stays_slow() {
        let floor = 0.78;
        assert_eq!(delta(floor, 0.5), BACKDROP_DELTA);
        assert!((delta(floor, floor) - FLOOR_EDGE_DELTA).abs() < 1e-5);
        assert!((delta(floor, FEET_LINE) - 1.0).abs() < 1e-5);
        assert!(delta(floor, 0.9) > 1.0 && delta(floor, 1.0) <= NEAR_DELTA_CAP);
    }

    #[test]
    fn bands_tile_the_floor_without_gaps_and_speed_up_toward_the_camera() {
        let list: Vec<_> = bands(0.8, 941, 2).collect();
        assert!((list[0].v0 - 753.0 / 941.0).abs() < 1e-6);
        assert_eq!(list.last().unwrap().v1, 1.0);
        assert!(list
            .windows(2)
            .all(|w| w[0].v1 == w[1].v0 && w[1].delta >= w[0].delta));
    }

    #[test]
    fn a_floor_line_below_the_feet_is_pulled_up_so_the_feet_row_still_scrolls() {
        let list: Vec<_> = bands(0.97, 941, 2).collect();
        assert!(list[0].v0 <= NEAREST_TOP + 0.01);
    }

    #[test]
    fn feet_row_tracks_the_camera_one_to_one() {
        let (a, _) = row_span(1.0, &frame(0.0));
        let (b, _) = row_span(1.0, &frame(100.0));
        assert!((a - b - 100.0).abs() < 1e-3);
    }

    #[test]
    fn the_whole_camera_travel_needs_no_mirrored_copy() {
        for cam in [-680.0, -300.0, 0.0, 300.0, 680.0] {
            for d in [FLOOR_EDGE_DELTA, 1.0, NEAR_DELTA_CAP] {
                let (left, width) = row_span(d, &frame(cam));
                assert_eq!(
                    copies(left, width, (0.0, 426.0)).count(),
                    1,
                    "cam {cam} delta {d}"
                );
            }
        }
    }

    #[test]
    fn mirrored_copies_cover_the_whole_view_and_alternate_orientation() {
        let tiles: Vec<_> = copies(-1500.0, 725.0, (0.0, 426.0)).collect();
        assert!(tiles.first().unwrap().0 <= 0.0);
        assert!(tiles.last().unwrap().0 + 725.0 >= 426.0);
        assert!(tiles.windows(2).all(|w| w[0].1 != w[1].1));
        assert_eq!(
            copies(0.0, 725.0, (0.0, 426.0)).collect::<Vec<_>>(),
            vec![(0.0, false)]
        );
    }
}
