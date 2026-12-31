use super::Vfx;
use crate::render::Gfx;
use crate::ui::Ui;
use casting::{Actor, Repertoire};
use naming::Technique;
use stage::Playing;
use std::sync::Arc;
use ume_engine::chardef::CharDef;
use ume_engine::fighter::Fighter;
use ume_engine::matchs::Match;

mod ascend;
mod casting;
mod clones;
mod drill;
mod finger;
mod naming;
mod sacrifice;
mod set;
mod sphere;
mod stage;
mod strokes;
#[cfg(test)]
mod tests;
mod title;
mod void_domain;
mod wave;

const SETTLING: u8 = 6;
const UNSKIPPABLE: f32 = 0.6;
const IDLE: i32 = 0;

struct Rising {
    technique: Technique,
    before: Option<Actor>,
    wait: u8,
}

struct Watched {
    id: u32,
    state: i32,
    form: u8,
    def: Arc<CharDef>,
    remap: Vec<((i32, i32), (i32, i32))>,
    body: Option<Actor>,
    rising: Option<Rising>,
    shown: Vec<Technique>,
}

impl Watched {
    fn meet(f: &Fighter) -> Self {
        Watched {
            id: f.id,
            state: f.state_no,
            form: f.form,
            def: f.anim_def.clone(),
            remap: f.remap.clone(),
            body: Actor::cast(f, IDLE),
            rising: None,
            shown: vec![],
        }
    }

    fn dress(&mut self, f: &Fighter) {
        if !Arc::ptr_eq(&self.def, &f.anim_def) || self.remap != f.remap {
            self.def = f.anim_def.clone();
            self.remap.clone_from(&f.remap);
            self.body = Actor::cast(f, IDLE);
        }
    }

    fn first_time(&mut self, technique: Technique) -> bool {
        let new = !self.shown.contains(&technique);
        if new {
            self.shown.push(technique);
        }
        new
    }
}

#[derive(Default)]
pub struct Theater {
    pub open: bool,
    watched: Vec<Watched>,
    repertoires: Vec<Repertoire>,
    playing: Option<Playing>,
}

impl Theater {
    pub fn playing(&self) -> bool {
        self.playing.is_some()
    }

    pub fn skip(&mut self) {
        if self
            .playing
            .as_ref()
            .is_some_and(|playing| playing.t >= UNSKIPPABLE)
        {
            self.playing = None;
        }
    }

    pub fn rehearse(&mut self, m: &Match, name: &str) {
        let technique = naming::technique_called(name)
            .or_else(|| naming::ascent_called(name).map(Technique::Ascend));
        let Some((technique, f)) = technique.zip(m.roots().next()) else {
            return;
        };
        self.playing = bill(technique, name, f, f.anim_no, Actor::cast(f, IDLE), m);
    }

    pub fn known_states(&self, f: &Fighter) -> Vec<i32> {
        self.repertoires
            .iter()
            .filter(|known| Arc::ptr_eq(&known.def, &f.def))
            .flat_map(|known| &known.moves)
            .map(|listed| listed.state)
            .collect()
    }

    pub(super) fn clear(&mut self) {
        self.watched.clear();
        self.playing = None;
    }

    pub(super) fn update(&mut self, dt: f32, sfx: &mut Vec<&'static str>) {
        let Some(playing) = self.playing.as_mut() else {
            return;
        };
        let before = playing.t;
        playing.t += dt.min(0.1);
        sfx.extend(
            stage::cues(playing.technique)
                .iter()
                .filter(|(at, _)| (before..playing.t).contains(at))
                .map(|(_, key)| *key),
        );
        if playing.t >= stage::length(playing.technique) {
            self.playing = None;
        }
    }

    pub(super) fn tick(&mut self, m: &Match) {
        if !self.open || m.crowded() || m.round_state != 2 {
            return;
        }
        for f in m.roots().filter(|f| !f.destroyed) {
            if let Some(playing) = self.watch(f, m) {
                self.playing = self.playing.take().or(Some(playing));
            }
        }
    }

    fn listed(&mut self, f: &Fighter) -> Option<(Technique, String)> {
        if !self
            .repertoires
            .iter()
            .any(|known| Arc::ptr_eq(&known.def, &f.def))
        {
            self.repertoires.push(Repertoire::of(&f.def));
        }
        let known = self
            .repertoires
            .iter()
            .find(|known| Arc::ptr_eq(&known.def, &f.def))?;
        let listed = known
            .moves
            .iter()
            .find(|listed| listed.state == f.state_no)?;
        Some((listed.technique, listed.name.clone()))
    }

    fn watch(&mut self, f: &Fighter, m: &Match) -> Option<Playing> {
        let listed = self.listed(f);
        let Some(watched) = self.watched.iter_mut().find(|watched| watched.id == f.id) else {
            self.watched.push(Watched::meet(f));
            return None;
        };
        let entered = watched.state != f.state_no;
        watched.state = f.state_no;
        if f.form > watched.form {
            let ascent = naming::ascent_called(f.active_form_name()).map(Technique::Ascend);
            watched.rising = ascent.map(|technique| Rising {
                technique,
                before: watched.body.take(),
                wait: SETTLING,
            });
        }
        watched.form = f.form;
        if let Some(rising) = watched.rising.as_mut() {
            rising.wait = rising.wait.saturating_sub(1);
            if rising.wait > 0 {
                return None;
            }
            let Rising {
                technique, before, ..
            } = watched.rising.take()?;
            watched.def = f.anim_def.clone();
            watched.remap.clone_from(&f.remap);
            watched.body = Actor::cast(f, IDLE);
            let name = f.active_form_name().to_string();
            return watched
                .first_time(technique)
                .then(|| bill(technique, &name, f, IDLE, before, m))
                .flatten();
        }
        watched.dress(f);
        let (technique, name) = listed.filter(|_| entered && f.alive && f.move_type != 'H')?;
        watched
            .first_time(technique)
            .then(|| bill(technique, &name, f, f.anim_no, None, m))
            .flatten()
    }
}

fn bill(
    technique: Technique,
    name: &str,
    f: &Fighter,
    anim: i32,
    before: Option<Actor>,
    m: &Match,
) -> Option<Playing> {
    let foe = m
        .roots()
        .find(|other| other.side != f.side && other.alive)
        .and_then(|other| Actor::cast(other, IDLE));
    Some(Playing {
        technique,
        name: crate::i18n::fighter_lines::shown(&name.replace('_', " ")).to_uppercase(),
        owner: f.base_def.display_name.to_uppercase(),
        t: 0.0,
        dir: if f.facing < 0.0 { -1.0 } else { 1.0 },
        star: Actor::cast(f, anim)?,
        before,
        foe,
    })
}

impl Vfx {
    pub fn draw_scene(&self, ui: &Ui, g: &mut Gfx) -> bool {
        let Some(playing) = &self.scenes.playing else {
            return false;
        };
        playing.draw(ui, g);
        true
    }
}
