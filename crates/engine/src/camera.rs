use crate::fighter::V2;
use crate::matchs::Match;

#[derive(Clone, Debug)]
pub struct ZoomRequest {
    pub scale: f32,
    pub delta: f32,
    pub pos: V2,
    pub lag: f32,
    pub delay: i32,
    pub time: i32,
    pub bound: bool,
    pub from: V2,
    pub fit: bool,
}

const FREE_SCALE_MIN: f32 = 0.25;
const FREE_SCALE_MAX: f32 = 4.0;
const FIT_ZOOM_RATE: f32 = 0.18;
const FIT_PAN_RATE: f32 = 0.22;
const FIT_MARGIN: f32 = 24.0;
const FIT_VIEW_MARGIN: f32 = 8.0;

pub(crate) struct FitCamera {
    pub zoom: f32,
    pub center_x: f32,
}

impl Match {
    pub(crate) fn fit_camera_target(&self) -> Option<FitCamera> {
        let request = self
            .zoom_request
            .as_ref()
            .filter(|request| request.time > 0 && request.fit)?;
        let focus = self.requested_focus().unwrap_or(request.from);
        let half = super::matchs::BASE_W * self.zoom_min.max(1.0) * 0.5;
        let half_y = super::matchs::BASE_H * self.zoom_min.max(1.0) * 0.5;
        let inside_x = (focus.x - request.from.x).abs() <= (half - FIT_VIEW_MARGIN).max(1.0);
        let inside_y = (focus.y - request.from.y).abs() <= (half_y - FIT_VIEW_MARGIN).max(1.0);
        if inside_x && inside_y {
            return None;
        }
        let span = (self.stage.bound_right - self.stage.bound_left).max(super::matchs::BASE_W);
        let zoom = ((span + FIT_MARGIN) / super::matchs::BASE_W)
            .max(self.zoom_min)
            .max(1.0);
        Some(FitCamera {
            zoom,
            center_x: (self.stage.bound_left + self.stage.bound_right) * 0.5,
        })
    }

    pub(crate) fn consume_zoom_tick(&mut self) {
        let Some(request) = self.zoom_request.as_mut() else {
            return;
        };
        if request.time > 0 {
            request.time -= 1;
        }
        if request.time <= 0 {
            self.zoom_request = None;
        }
    }

    pub(crate) fn step_fit_camera(&mut self, fit: &FitCamera) {
        self.zoom += (fit.zoom - self.zoom) * FIT_ZOOM_RATE;
        if (fit.zoom - self.zoom).abs() < 0.001 {
            self.zoom = fit.zoom;
        }
        self.apply_zoom();
        self.camera.x += (fit.center_x - self.camera.x) * FIT_PAN_RATE;
    }

    pub fn effective_bound_high(&self) -> f32 {
        let cam = &self.stage.camera;
        if cam.dynamic_bound_high {
            self.stage.bound_high - cam.bound_high_delta * (self.zoom - 1.0).max(0.0)
        } else {
            self.stage.bound_high
        }
    }

    pub fn camera_scale(&self) -> f32 {
        1.0 / self.zoom.max(f32::EPSILON)
    }

    pub fn zoom_limits(&self) -> (f32, f32) {
        let nearest = 1.0 / self.stage.zoom_in.max(1.0);
        let farthest = self
            .zoom_max
            .max(1.0 / self.stage.zoom_out.clamp(f32::EPSILON, 1.0))
            .max(1.0);
        (nearest, farthest)
    }

    pub fn warn_once(&mut self, message: &str) {
        if self.warnings.iter().any(|w| w == message) {
            return;
        }
        eprintln!("{message}");
        self.warnings.push(message.to_string());
    }

    pub fn request_zoom(&mut self, request: ZoomRequest) {
        self.zoom_request = Some(request);
    }

    pub(crate) fn requested_width(&mut self) -> Option<f32> {
        let request = self
            .zoom_request
            .as_mut()
            .filter(|request| request.time > 0);
        let Some(request) = request else {
            self.zoom_request = None;
            return None;
        };
        request.time -= 1;
        Some((1.0 / request.scale.max(FREE_SCALE_MIN)).max(1.0))
    }

    pub(crate) fn requested_focus(&self) -> Option<V2> {
        let request = self
            .zoom_request
            .as_ref()
            .filter(|request| request.time > 0 && (request.pos.x != 0.0 || request.pos.y != 0.0))?;
        Some(V2 {
            x: request.from.x + request.pos.x,
            y: request.from.y + request.pos.y,
        })
    }

    pub(crate) fn step_zoom(&mut self, natural: f32) -> (V2, bool) {
        let mut target = natural;
        let mut speed = None;
        let mut offset = V2::default();
        let mut bound = true;
        let (nearest, farthest) = self.zoom_limits();
        if let Some(r) = self.zoom_request.as_mut() {
            bound = r.bound;
            if r.time <= 0 {
                self.zoom_request = None;
            } else {
                r.time -= 1;
                if r.fit {
                    if r.time <= 0 {
                        self.zoom_request = None;
                    }
                } else {
                    let wants_in = r.scale > 1.0;
                    if wants_in && r.delay > 0 {
                        r.delay -= 1;
                    } else {
                        let (lo, hi) = if r.bound {
                            (nearest, farthest)
                        } else {
                            (1.0 / FREE_SCALE_MAX, 1.0 / FREE_SCALE_MIN)
                        };
                        target = (1.0 / r.scale.max(f32::EPSILON)).clamp(lo, hi);
                        speed = Some((1.0 - r.lag).clamp(0.0, 1.0));
                        r.scale += r.delta;
                    }
                    offset = r.pos;
                }
            }
        }
        let rate = speed
            .unwrap_or(if target > self.zoom {
                self.stage.camera.zoom_out_speed
            } else {
                self.stage.camera.zoom_in_speed
            })
            .clamp(0.0, 1.0);
        if (target - self.zoom).abs() > f32::EPSILON {
            self.zoom += (target - self.zoom) * rate;
            self.apply_zoom();
        }
        (offset, bound)
    }

    pub fn zoom_var(&self, key: &str) -> f64 {
        let (nearest, farthest) = self.zoom_limits();
        let r = self.zoom_request.as_ref();
        match key {
            "scale" => self.camera_scale() as f64,
            "target" => r.map_or(self.camera_scale(), |r| r.scale) as f64,
            "active" => r.is_some() as i32 as f64,
            "time" => r.map_or(0, |r| r.time) as f64,
            "posx" | "pos.x" => r.map_or(0.0, |r| r.pos.x) as f64,
            "posy" | "pos.y" => r.map_or(0.0, |r| r.pos.y) as f64,
            "lag" => r.map_or(0.0, |r| r.lag) as f64,
            "delta" => r.map_or(0.0, |r| r.delta) as f64,
            "delay" | "zoomindelay" => r.map_or(0, |r| r.delay) as f64,
            "bound" => r.is_none_or(|r| r.bound) as i32 as f64,
            "min" => (1.0 / farthest) as f64,
            "max" => (1.0 / nearest) as f64,
            _ => 0.0,
        }
    }
}

pub fn zoom_var_is_float(key: &str) -> bool {
    !matches!(key, "active" | "time" | "delay" | "zoomindelay" | "bound")
}
