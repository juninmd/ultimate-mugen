use super::Vfx;
use crate::comic::ink::{self, Ink};
use crate::gfx::*;
use crate::render::Gfx;
use crate::ui::Ui;
use ume_engine::fighter::Fighter;
use ume_engine::matchs::{Event, Match};

mod cutin;
mod draw;
mod words;
use words::Sound;

const MOST_WORDS: usize = 2;
const REST: f32 = 0.42;
const CROWD_REST: f32 = 0.8;
const INK_REST: f32 = 1.0;
const LONG_AGO: f32 = 99.0;
const HARD_HIT: f32 = 90.0;

struct Word {
    text: &'static str,
    at: (f32, f32),
    dir: f32,
    size: f32,
    fill: Color,
    age: f32,
}

#[derive(Clone, Copy)]
struct View {
    left: f32,
    top: f32,
    scale: f32,
}

pub struct Comic {
    pub on: bool,
    pub form: String,
    words: Vec<Word>,
    quiet: f32,
    since_blow: f32,
    spoken: usize,
    view: Option<View>,
}

impl Default for Comic {
    fn default() -> Self {
        Comic {
            on: false,
            form: String::new(),
            words: Vec::with_capacity(MOST_WORDS),
            quiet: LONG_AGO,
            since_blow: LONG_AGO,
            spoken: 0,
            view: None,
        }
    }
}

impl Comic {
    pub(super) fn update(&mut self, dt: f32) {
        self.quiet += dt;
        self.since_blow += dt;
        for word in &mut self.words {
            word.age += dt;
        }
        self.words.retain(|word| word.age < draw::LIFE);
    }

    fn write(&mut self, word: Word) {
        if self.words.len() == MOST_WORDS {
            self.words.remove(0);
        }
        self.quiet = 0.0;
        self.words.push(word);
    }

    pub fn see(&mut self, g: &Gfx, m: &Match, shx: f32, shy: f32) {
        let origin = g.world(m, shx, shy)(0.0, 0.0);
        self.view = Some(View {
            left: origin.x,
            top: origin.y,
            scale: g.view_scale,
        });
    }

    pub fn head(&self, ui: &Ui, f: &Fighter) -> Option<(f32, f32)> {
        let view = self.view?;
        let y = f.pos.y + f.lane - crate::cinematic::standing_height(f) * 0.9;
        let at = ui.to_virtual(vec2(
            view.left + f.pos.x * view.scale,
            view.top + y * view.scale,
        ));
        Some((at.x, at.y))
    }

    pub fn heads(&self, ui: &Ui, m: &Match) -> [Option<(f32, f32)>; 2] {
        [0, 1].map(|side| {
            m.roots()
                .find(|f| f.side == side)
                .and_then(|f| self.head(ui, f))
        })
    }
}

fn freezes(ev: &Event) -> bool {
    matches!(ev, Event::Ko { .. } | Event::BossStun { .. })
}

impl Vfx {
    pub fn inked(&self, gain: f32) -> Option<(Ink, (f32, f32))> {
        let calm = gain <= 0.2 || crate::tweaks::current().flash_reduced();
        ink::frame(self.comic.since_blow)
            .filter(|_| self.comic.on && !calm)
            .map(|ink| (ink, self.ko_focus))
    }

    pub(super) fn comic_event(&mut self, ev: &Event, m: &Match) {
        if !self.comic.on {
            return;
        }
        if freezes(ev) && self.comic.since_blow > INK_REST {
            self.comic.since_blow = 0.0;
            self.invert_t = 0.0;
            self.flash = 0.0;
        }
        let fighter = |id: &u32| m.fighters.iter().find(|f| f.id == *id);
        match ev {
            Event::Hit {
                damage,
                guarded,
                heavy,
                attacker,
                defender,
                ..
            } => {
                let (Some(a), Some(d)) = (m.fighters.get(*attacker), m.fighters.get(*defender))
                else {
                    return;
                };
                let broken = d.ikemen.guard_break || d.state_no == 5400;
                if (*guarded && !broken) || !(*heavy || *damage >= HARD_HIT || broken) {
                    return;
                }
                let rest = if m.crowded() { CROWD_REST } else { REST };
                if self.comic.quiet < rest || (m.crowded() && !self.priority) {
                    return;
                }
                let sound = if broken {
                    Sound::Break
                } else {
                    Sound::Blow(a.def.element)
                };
                let dir = if a.pos.x <= d.pos.x { 1.0 } else { -1.0 };
                self.comic_sound(sound, Self::above(d), dir, draw::size_for(*damage));
            }
            Event::BossStun { fighter: id } => {
                let Some(f) = fighter(id) else { return };
                let (x, y, _) = Self::chest_of(f);
                self.ko_focus = (x, y);
                self.comic_sound(Sound::Break, Self::above(f), f.facing, draw::LOUDEST);
            }
            Event::Transform { fighter: id } | Event::BossPhase { fighter: id, .. } => {
                let Some(f) = fighter(id).filter(|_| self.priority || !m.crowded()) else {
                    return;
                };
                self.comic_sound(Sound::Power, Self::above(f), -f.facing, draw::LOUDEST);
            }
            Event::WallShatter {
                x, y, right_wall, ..
            } => {
                self.comic_sound(
                    Sound::Crash,
                    (*x, *y - 40.0),
                    if *right_wall { -1.0 } else { 1.0 },
                    draw::LOUDEST,
                );
            }
            Event::Clash { x, y, .. } => {
                self.comic_sound(Sound::Clash, (*x, *y - 30.0), 1.0, draw::size_for(150.0))
            }
            _ => {}
        }
    }

    pub(super) fn comic_sound(&mut self, sound: Sound, at: (f32, f32), dir: f32, size: f32) {
        self.comic.spoken = self.comic.spoken.wrapping_add(1);
        let (text, fill) = words::letters(sound, self.comic.spoken);
        self.comic.write(Word {
            text,
            at,
            dir,
            size,
            fill,
            age: 0.0,
        });
    }

    pub(super) fn comic_defeat(&mut self, f: &Fighter) {
        self.comic_sound(
            Sound::Knockout,
            Self::above(f),
            -f.facing,
            draw::size_for(150.0),
        );
    }

    fn above(f: &Fighter) -> (f32, f32) {
        (
            f.pos.x,
            f.pos.y + f.lane - crate::cinematic::standing_height(f) * 0.86,
        )
    }
}

#[cfg(test)]
#[path = "comic/tests.rs"]
mod tests;
