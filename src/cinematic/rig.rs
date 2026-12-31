use super::framing::{center_above, keep_inside, Figure};
use super::{frame, Frame, Phase};
use ume_engine::matchs::Match;

const SNAP_BIAS: f32 = 0.01;
const RELEASE_GLIDE: f32 = 0.3;

#[derive(Clone, Copy, Default)]
struct Glide {
    at: f32,
    speed: f32,
}

impl Glide {
    fn follow(&mut self, target: f32, seconds: f32, dt: f32) {
        let omega = 2.0 / seconds.max(0.01);
        let x = omega * dt;
        let decay = 1.0 / (1.0 + x + 0.48 * x * x + 0.235 * x * x * x);
        let gap = self.at - target;
        let push = (self.speed + omega * gap) * dt;
        self.speed = (self.speed - omega * push) * decay;
        self.at = target + (gap + push) * decay;
    }

    fn snap(&mut self, target: f32) {
        *self = Glide {
            at: target,
            speed: 0.0,
        };
    }
}

#[derive(Clone, Copy)]
struct Target {
    zoom: f32,
    bias: f32,
    figure: Option<Figure>,
    sweep: f32,
    glide: f32,
}

impl Default for Target {
    fn default() -> Self {
        Target {
            zoom: 0.0,
            bias: 0.0,
            figure: None,
            sweep: 0.0,
            glide: RELEASE_GLIDE,
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct Rig {
    zoom: Glide,
    bias: Glide,
    x: Glide,
    feet: Glide,
    height: Glide,
    sweep: Glide,
    shake: f32,
    phase: Option<Phase>,
    started: bool,
    target: Target,
    aim: Option<f32>,
}

fn target_of(m: &Match, frame: &Frame) -> Target {
    let figure = Figure::around(
        m.roots()
            .filter(|f| !f.destroyed && frame.covers(f.side.min(1), m.winner_side)),
    );
    let closest = figure.map_or(0.0, |f| f.closest_zoom((m.view_w, m.view_h)) - 1.0);
    Target {
        zoom: frame.sample.zoom.min(closest),
        bias: figure.map_or(0.0, |_| frame.sample.focus),
        figure,
        sweep: frame.sample.sweep,
        glide: frame.sample.glide,
    }
}

impl Rig {
    pub fn retarget(&mut self, m: &Match) {
        let frame = frame(m).filter(|_| !m.crowded());
        self.phase = frame.map(|f| f.phase);
        self.shake = frame.map_or(0.0, |f| f.sample.shake);
        self.target = frame.map_or_else(Target::default, |f| target_of(m, &f));
        if !std::mem::replace(&mut self.started, true) {
            self.zoom.snap(self.target.zoom);
            self.bias.snap(self.target.bias);
        }
    }

    pub fn ease(&mut self, dt: f32) {
        let glide = self.target.glide;
        if let Some(figure) = self.target.figure {
            if self.bias.at < SNAP_BIAS {
                self.x.snap(figure.x);
                self.feet.snap(figure.feet);
                self.height.snap(figure.height);
            } else {
                self.x.follow(figure.x, glide, dt);
                self.feet.follow(figure.feet, glide, dt);
                self.height.follow(figure.height, glide, dt);
            }
        }
        self.zoom.follow(self.target.zoom, glide, dt);
        self.bias.follow(self.target.bias, glide, dt);
        self.sweep.follow(self.target.sweep, glide, dt);
    }

    pub fn ends_the_round(&self) -> bool {
        matches!(self.phase, Some(Phase::Ko | Phase::Victory))
    }

    pub fn zoom(&self, gain: f32) -> f32 {
        self.zoom.at.max(0.0) * gain
    }

    pub fn shake(&self, gain: f32) -> f32 {
        self.shake * gain
    }

    fn lean(&self, gain: f32) -> f32 {
        (self.bias.at * gain).clamp(0.0, 1.0)
    }

    pub fn focus(&self, mid: (f32, f32), gain: f32) -> (f32, f32) {
        let lean = self.lean(gain);
        let chest = self.feet.at - self.height.at * super::CHEST;
        (
            mid.0 + (self.x.at - mid.0) * lean,
            mid.1 + (chest - mid.1) * lean,
        )
    }

    pub fn travel(&mut self, m: &mut Match, gain: f32) -> f32 {
        let resting = m.camera.x;
        let lean = self.lean(gain);
        self.aim = None;
        if lean > SNAP_BIAS && !m.power_arena && m.ring3d.is_none() {
            let aim = resting + (self.x.at - resting) * lean + self.sweep.at * gain;
            self.aim = Some(aim);
            m.camera.x = ume_engine::clamp::ordered(
                aim,
                m.stage.bound_left.min(resting),
                m.stage.bound_right.max(resting),
            );
        }
        resting
    }

    pub fn center(&self, m: &Match, zoom: f32, anchor: (f32, f32), gain: f32) -> (f32, f32) {
        let lean = self.lean(gain);
        let (w, h) = (m.view_w, m.view_h);
        let about = |at: f32, size: f32| at + (size * 0.5 - at) / zoom.max(f32::EPSILON);
        let (free_x, free_y) = (about(anchor.0, w), about(anchor.1, h));
        if zoom <= 1.0 {
            return (free_x, free_y);
        }
        let x = self.aim.unwrap_or(self.x.at) - m.camera.x + w * 0.5;
        let y = center_above(self.feet.at - m.view_top() + m.stage.zoffset, h, zoom);
        (
            keep_inside(free_x + (x - free_x) * lean, w, zoom),
            keep_inside(free_y + (y - free_y) * lean, h, zoom),
        )
    }
}
