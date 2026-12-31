use super::actors::{Cast, Paint, Placed};
use super::direction::{ease, Beat, Shot, View};
use super::transition::{self, Cut, Frame};
use super::weather;
use super::{effects, eyes, impact, plates};
use crate::app::App;
use crate::gfx::*;
use crate::ui::{VH, VW};

pub(super) const LETTERBOX: f32 = 54.0;
const FADE_IN: f32 = 0.35;
const OPEN_AIR: &str = "dawn";
const MORPH_START: f32 = 0.7;
const MORPH_SECS: f32 = 2.2;

pub(super) fn light(c: Color) -> Color {
    let lift = |v: f32| v + (1.0 - v) * 0.4;
    Color::new(lift(c.r), lift(c.g), lift(c.b), 1.0)
}

pub(super) fn mix(a: f32, b: f32, k: f32) -> f32 {
    a + (b - a) * k
}

pub(super) fn framing([from, to]: [View; 2], k: f32) -> View {
    let zoom = mix(from.zoom, to.zoom, k).max(1.0);
    let (half_w, half_h) = (VW / 2.0 / zoom, VH / 2.0 / zoom);
    View {
        x: mix(from.x, to.x, k).clamp(half_w, VW - half_w),
        y: mix(from.y, to.y, k).clamp(half_h, VH - half_h + LETTERBOX / zoom),
        zoom,
    }
}

fn shown_view(shot: &Shot, t: f32) -> View {
    if crate::tweaks::current().reduce_motion {
        return framing(shot.view, 1.0);
    }
    let view = framing(shot.view, ease(t / shot.secs));
    let (dx, dy) = effects::tremor(shot.effect, t);
    framing(
        [View {
            x: view.x + dx,
            y: view.y + dy,
            zoom: view.zoom.max(1.03),
        }; 2],
        1.0,
    )
}

impl App {
    pub(super) fn play_shot(&mut self, shot: &Shot, beat: &Beat, cast: &Cast, t: f32) {
        let before = transition::record(shot, beat, t);
        self.ui.rect(0.0, 0.0, VW, VH, BLACK);
        if crate::tweaks::current().reduce_motion {
            self.paint_shot(shot, beat, cast, t);
            return;
        }
        match (transition::cut(shot, before.is_some(), t), &before) {
            (Cut::Slash(k), Some(old)) => {
                self.paint_shot(&old.shot, &old.beat, cast, old.t);
                let shape = transition::slash(&self.ui, k, beat.page % 2 == 1);
                self.clipped(&shape, |app| app.paint_shot(shot, beat, cast, t));
                transition::slash_edge(&self.ui, &shape, weather::of(shot.plate).rim);
            }
            (Cut::Shatter(k), Some(old)) => {
                self.paint_shot(shot, beat, cast, t);
                self.shatter(old, cast, k);
            }
            (Cut::Fade, _) => {
                self.paint_shot(shot, beat, cast, t);
                let veil = 1.0 - (t / FADE_IN).min(1.0);
                self.ui
                    .rect(0.0, 0.0, VW, VH, Color::new(0.0, 0.0, 0.0, veil));
            }
            _ => self.paint_shot(shot, beat, cast, t),
        }
        if eyes::stares(beat, shot) {
            self.stare_down(beat, cast, t);
        }
    }

    fn clipped(&mut self, shape: &[Vec2], paint: impl FnOnce(&mut App)) {
        self.scene_clip = shape.to_vec();
        set_clip(Some(shape));
        paint(self);
        set_clip(None);
        self.scene_clip.clear();
    }

    fn shatter(&mut self, old: &Frame, cast: &Cast, k: f32) {
        let (home, s) = ((self.ui.ox, self.ui.oy), self.ui.s);
        let (shot, view) = (&old.shot, shown_view(&old.shot, old.t));
        let rim = weather::of(shot.plate).rim;
        let figures: Vec<Placed> = shot
            .cast
            .iter()
            .filter_map(|actor| self.place_actor(actor, &old.beat, cast, &view, old.t))
            .collect();
        let shards = transition::shards(k);
        let shape = |ui: &crate::ui::Ui, corners: [(f32, f32); 3]| {
            corners.map(|(x, y)| vec2(ui.x(x), ui.y(y)))
        };
        for figures in [None, Some(&figures)] {
            for shard in &shards {
                (self.ui.ox, self.ui.oy) = (home.0 + shard.shift.0 * s, home.1 + shard.shift.1 * s);
                let edge = shape(&self.ui, shard.corners);
                set_clip(Some(&edge));
                let Some(figures) = figures else {
                    self.draw_plate(shot.becomes.unwrap_or(shot.plate), &view, 1.0);
                    continue;
                };
                for figure in figures {
                    let mut sprite = figure.sprite.clone();
                    sprite.at = sprite.at + vec2(shard.shift.0 * s, shard.shift.1 * s);
                    sprite.silhouette(0.0, -2.0 * s, Color::new(rim.r, rim.g, rim.b, 0.6));
                    sprite.draw(figure.tint);
                }
                set_clip(None);
                crate::poly::outline(&edge, 2.0 * s, Color::new(1.0, 1.0, 1.0, 0.75));
            }
        }
        (self.ui.ox, self.ui.oy) = home;
    }

    fn paint_shot(&mut self, shot: &Shot, beat: &Beat, cast: &Cast, t: f32) {
        let calm = crate::tweaks::current().reduce_motion;
        let view = shown_view(shot, t);
        let ground = self.scene_ground(beat.kind);
        let climate = if ground.is_some() {
            weather::of(OPEN_AIR)
        } else {
            weather::of(
                shot.becomes
                    .filter(|_| t > MORPH_START + MORPH_SECS * 0.5)
                    .unwrap_or(shot.plate),
            )
        };
        let blow = impact::at(shot.effect, t).filter(|_| !crate::tweaks::current().flash_reduced());
        if let Some(blow) = blow {
            impact::backdrop(
                &blow,
                &self.ui,
                impact::center(shot, |x, y| effects::project(&view, x, y)),
            );
            for actor in &shot.cast {
                self.draw_actor(actor, beat, cast, &view, t, &Paint::Flat(blow.figures));
            }
            return;
        }
        let morph = if calm {
            1.0
        } else {
            ease((t - MORPH_START) / MORPH_SECS)
        };
        let shown = match &ground {
            Some(image) => {
                self.draw_ground(image, &view);
                true
            }
            None => self.draw_plate(shot.plate, &view, 1.0),
        };
        if !shown {
            crate::screen_art::ScreenArt::Cutscene.draw(&self.ui, 0.6);
        }
        if let Some(next) = shot.becomes {
            self.draw_plate(next, &view, morph);
        }
        weather::behind(&self.ui, &climate, &view);
        effects::behind(self, shot, &view, t);
        for actor in &shot.cast {
            self.draw_actor(actor, beat, cast, &view, t, &Paint::Lit(climate));
        }
        effects::in_front(self, shot, &view, t);
        weather::in_front(&self.ui, &climate, &view);
    }

    fn draw_plate(&self, file: &'static str, view: &View, opacity: f32) -> bool {
        let Some(plate) = plates::get(file) else {
            return false;
        };
        let k = plate.width() / VW;
        let (w, h) = (VW / view.zoom, VH / view.zoom);
        let top = view.y - h / 2.0;
        let tall = h.min(VH - top);
        let source = Rect::new((view.x - w / 2.0) * k, top * k, w * k, tall * k);
        let params = DrawTextureParams {
            source: Some(source),
            dest_size: Some(vec2(VW * self.ui.s, tall * view.zoom * self.ui.s)),
            linear: true,
            ..Default::default()
        };
        draw_texture_ex(
            &plate,
            self.ui.x(0.0),
            self.ui.y(0.0),
            Color::new(1.0, 1.0, 1.0, opacity),
            params,
        );
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_camera_stays_inside_the_plate_at_any_zoom() {
        for zoom in [1.0, 1.3, 2.0] {
            for (x, y) in [(-500.0, -500.0), (640.0, 360.0), (3000.0, 3000.0)] {
                let v = framing([View { x, y, zoom }; 2], 0.5);
                assert!(v.x - VW / 2.0 / zoom >= -0.01 && v.x + VW / 2.0 / zoom <= VW + 0.01);
                assert!(
                    v.y - VH / 2.0 / zoom >= -0.01
                        && v.y + VH / 2.0 / zoom <= VH + LETTERBOX / zoom + 0.01
                );
            }
        }
    }
}
