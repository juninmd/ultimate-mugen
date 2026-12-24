#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Special,
    Light,
    Heavy,
    Wave,
    Jump,
    Dash,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Intent {
    pub x: f32,
    pub z: f32,
    pub light: bool,
    pub heavy: bool,
    pub wave: bool,
    pub special: bool,
    pub jump: bool,
    pub dash: bool,
    pub dash_held: bool,
    pub guard: bool,
}

impl Intent {
    pub fn pressed(&self) -> Option<Action> {
        [
            (self.special, Action::Special),
            (self.light, Action::Light),
            (self.heavy, Action::Heavy),
            (self.wave, Action::Wave),
            (self.jump, Action::Jump),
            (self.dash, Action::Dash),
        ]
        .into_iter()
        .find_map(|(on, action)| on.then_some(action))
    }

    pub fn amount(&self) -> f32 {
        self.x.hypot(self.z).min(1.0)
    }
}
