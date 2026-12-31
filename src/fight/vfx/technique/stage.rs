use super::casting::Actor;
use super::naming::{self, Technique};
use super::set::{ramp, Set};
use super::{ascend, clones, drill, finger, sacrifice, sphere, title, void_domain, wave};
use crate::fight::vfx::awakening::pen::Rgb;
use crate::gfx::*;
use crate::render::Gfx;
use crate::ui::Ui;

const SHUTTER: f32 = 0.16;

pub(super) struct Playing {
    pub technique: Technique,
    pub name: String,
    pub owner: String,
    pub t: f32,
    pub dir: f32,
    pub star: Actor,
    pub before: Option<Actor>,
    pub foe: Option<Actor>,
}

type Cue = (f32, &'static str);

pub(super) fn length(technique: Technique) -> f32 {
    match technique {
        Technique::Clones => clones::LENGTH,
        Technique::Wave => wave::LENGTH,
        Technique::Void => void_domain::LENGTH,
        Technique::SpiritSphere => sphere::LENGTH,
        Technique::FingerShot => finger::LENGTH,
        Technique::Drill => drill::LENGTH,
        Technique::Sacrifice => sacrifice::LENGTH,
        Technique::Ascend(_) => ascend::LENGTH,
    }
}

pub(super) fn cues(technique: Technique) -> &'static [Cue] {
    use super::naming::Ascent::*;
    match technique {
        Technique::Clones => &[
            (0.12, "lockin"),
            (0.55, "burst"),
            (0.75, "gust"),
            (0.95, "gust"),
            (1.15, "burst"),
        ],
        Technique::Wave => &[
            (0.05, "aura_light"),
            (0.5, "aura_light"),
            (1.3, "burst"),
            (1.34, "quake"),
        ],
        Technique::Void => &[
            (0.1, "aura_shadow"),
            (0.85, "transform3"),
            (1.3, "aura_wind"),
        ],
        Technique::SpiritSphere => &[
            (0.05, "aura_light"),
            (0.8, "aura_wind"),
            (1.95, "swingh"),
            (2.3, "quake"),
        ],
        Technique::FingerShot => &[(0.05, "aura_light"), (0.95, "burst"), (1.0, "gust")],
        Technique::Drill => &[
            (0.05, "aura_lightning"),
            (0.55, "thunder"),
            (1.05, "burst"),
            (1.1, "swingh"),
        ],
        Technique::Sacrifice => &[
            (0.05, "quake"),
            (0.7, "aura_light"),
            (1.3, "ko"),
            (1.36, "quake"),
        ],
        Technique::Ascend(ascent) => match ascent {
            Golden => &[(0.1, "quake"), (1.0, "transform")],
            Sparking => &[
                (0.1, "aura_lightning"),
                (0.6, "thunder"),
                (1.0, "transform2"),
                (1.3, "aura_lightning"),
            ],
            Unbound => &[
                (0.05, "quake"),
                (0.55, "quake"),
                (1.0, "transform3"),
                (1.05, "thunder"),
            ],
            Primal => &[
                (0.1, "aura_shadow"),
                (1.0, "transform3"),
                (1.1, "aura_fire"),
            ],
            Divine => &[(0.1, "aura_light"), (1.0, "transform2"), (1.1, "aura_fire")],
            Azure => &[
                (0.1, "aura_light"),
                (1.0, "guardbreak"),
                (1.02, "transform3"),
            ],
            Instinct => &[(0.1, "aura_water"), (1.0, "aura_wind"), (1.05, "transform")],
            Ego => &[
                (0.1, "quake"),
                (0.6, "aura_shadow"),
                (1.0, "transform3"),
                (1.05, "quake"),
            ],
            Branded => &[(0.1, "aura_shadow"), (0.5, "thunder"), (1.0, "transform3")],
        },
    }
}

fn title_of(playing: &Playing) -> (Rgb, f32) {
    match playing.technique {
        Technique::Clones => ([1.0, 0.6, 0.22], 0.62),
        Technique::Wave => (wave::color(naming::crimson(&playing.name)), 1.36),
        Technique::Void => (void_domain::VIOLET, 0.95),
        Technique::SpiritSphere => (sphere::SKY, 0.25),
        Technique::FingerShot => (finger::CYAN, 0.98),
        Technique::Drill => (drill::GOLD, 1.1),
        Technique::Sacrifice => (sacrifice::GOLD, 0.2),
        Technique::Ascend(ascent) => (ascend::color(ascent), ascend::BURST + 0.1),
    }
}

fn shutter(ui: &Ui, open: f32) -> [Vec2; 4] {
    let (wide, tall) = (screen_width(), screen_height());
    let lean = tall * 0.22 * (1.0 - open);
    let half = (tall * 0.5 + 8.0 * ui.s) * open;
    let middle = tall * 0.5;
    [
        vec2(0.0, middle - half + lean),
        vec2(wide, middle - half - lean),
        vec2(wide, middle + half - lean),
        vec2(0.0, middle + half + lean),
    ]
}

impl Playing {
    pub fn draw(&self, ui: &Ui, g: &mut Gfx) {
        let looks = crate::tweaks::current();
        let length = length(self.technique);
        let open = if looks.reduce_motion {
            1.0
        } else {
            ramp(self.t, 0.0, SHUTTER) * (1.0 - ramp(self.t, length - SHUTTER, length))
        };
        if open <= 0.01 {
            return;
        }
        let mut set = Set {
            ui,
            g,
            t: self.t,
            length,
            dir: self.dir,
            calm: looks.shake_reduced(),
            soft_flash: looks.flash_reduced(),
            quake: 0.0,
            star: &self.star,
            before: self.before.as_ref(),
            foe: self.foe.as_ref(),
            crimson: naming::crimson(&self.name),
        };
        if open < 1.0 {
            set_clip(Some(&shutter(ui, open)));
        }
        match self.technique {
            Technique::Clones => clones::draw(&mut set),
            Technique::Wave => wave::draw(&mut set),
            Technique::Void => void_domain::draw(&mut set),
            Technique::SpiritSphere => sphere::draw(&mut set),
            Technique::FingerShot => finger::draw(&mut set),
            Technique::Drill => drill::draw(&mut set),
            Technique::Sacrifice => sacrifice::draw(&mut set),
            Technique::Ascend(ascent) => ascend::draw(&mut set, ascent),
        }
        set.quake = 0.0;
        let (color, from) = title_of(self);
        title::bars(&set, color);
        title::card(&set, &self.name, &self.owner, color, from);
        set_clip(None);
    }
}
