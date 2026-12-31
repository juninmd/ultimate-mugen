use super::actor;
use super::assets::{self, Load};
use super::view::{heading, spot, View};
use crate::gfx::*;
use ume_arena3d_view::{Framing, Mark, Mode, Shot, Theater};
use ume_engine::fighter::Fighter;
use ume_engine::flags::asf;
use ume_engine::matchs::Match;
use ume_shell::quad::set_backdrop;

const DARKENED: f32 = 0.42;
const ENTRANCE: f32 = 1.6;
const FALLEN: f32 = 1.5;
const CHARGE: f32 = 0.7;
const TICK: f32 = 1.0 / 60.0;
const FEET: f32 = 0.42;
const ROOM: f32 = 210.0;

#[derive(Default)]
pub struct Stage {
    theater: Option<Theater>,
    side_view: bool,
    ticks: i64,
    held: f32,
    round: i32,
    turned: f32,
    hero: usize,
    camera_held: [bool; 2],
}

pub struct Shown {
    pub shake: [f32; 2],
    pub hero: usize,
    pub calm: bool,
}

fn duel(m: &Match) -> Option<[&Fighter; 2]> {
    let of = |side: usize| m.roots().find(|f| f.side == side && !f.destroyed);
    Some([of(0)?, of(1)?])
}

fn shot(m: &Match, pair: &[&Fighter; 2], held: f32, calm: bool) -> Shot {
    if calm {
        return Shot::Play;
    }
    let close_up = |actor: usize| crate::model3d::is_3d(&pair[actor].def.id);
    let roomy = (pair[0].pos.x - pair[1].pos.x).abs() > ROOM;
    if let Some(actor) = super_owner(m, pair).filter(|actor| roomy && close_up(*actor)) {
        return Shot::Charge {
            actor,
            k: (held / CHARGE).min(1.0),
        };
    }
    let seconds = m.round_time as f32 * TICK;
    let winner = usize::try_from(m.winner_side).ok().filter(|side| *side < 2);
    match (m.round_state, winner) {
        (0 | 1, _) if m.round_no == 1 && m.intro_ticks > 0 && !m.intro_skipped => {
            let clock = if m.round_state == 0 { 0.0 } else { seconds };
            let second = clock >= ENTRANCE;
            let actor = usize::from(second);
            if !close_up(actor) {
                return Shot::Play;
            }
            Shot::Entrance {
                actor,
                k: ((clock - if second { ENTRANCE } else { 0.0 }) / ENTRANCE).min(1.0),
            }
        }
        (3, Some(winner)) if m.won_by_ko && seconds < FALLEN => {
            Shot::Knockout { actor: 1 - winner }
        }
        (3 | 4, Some(winner)) => Shot::Knockout { actor: winner },
        _ => Shot::Play,
    }
}

fn super_owner(m: &Match, pair: &[&Fighter; 2]) -> Option<usize> {
    let pause = m.pause.as_ref().filter(|p| p.is_super)?;
    let by = m.fighters.iter().find(|f| f.id == pause.by)?;
    pair.iter().position(|f| f.id == by.id || f.id == by.root)
}

impl Stage {
    pub fn swap_camera(&mut self) {
        self.side_view = !self.side_view;
        let mode = self.mode();
        if let Some(theater) = &mut self.theater {
            theater.rail.mode = mode;
            theater.rail.cut();
        }
    }

    pub fn side_view(&self) -> bool {
        self.side_view
    }

    pub fn aim_side_view(&mut self, on: bool) {
        self.side_view = on;
    }

    pub fn hero(&self) -> usize {
        self.hero
    }

    pub fn turned(&self) -> f32 {
        if self.turned == 0.0 {
            1.0
        } else {
            self.turned
        }
    }

    pub fn camera_pressed(&mut self, held: bool, slot: usize) -> bool {
        let before = std::mem::replace(&mut self.camera_held[slot.min(1)], held);
        held && !before
    }

    fn mode(&self) -> Mode {
        if self.side_view {
            Mode::Side
        } else {
            Mode::Behind
        }
    }

    fn ready(&mut self) -> bool {
        if self.theater.is_none() {
            if let Load::Ready(arena) = assets::load() {
                self.theater = Some(Theater::new(&arena, self.mode()));
            }
        }
        self.theater.is_some()
    }

    pub fn open(&mut self, m: &Match, look: &Shown) -> Option<View> {
        let (ring, pair) = (m.ring3d.as_ref()?, duel(m)?);
        if !self.ready() {
            return None;
        }
        let ticks = (m.game_time - self.ticks).clamp(0, 6) as f32;
        self.ticks = m.game_time;
        self.hero = look.hero;
        let real = get_frame_time().min(0.1);
        self.held = if super_owner(m, &pair).is_some() {
            self.held + real
        } else {
            0.0
        };
        let shot = shot(m, &pair, self.held, look.calm);
        let mark = |f: &Fighter| {
            let way = heading(m.ring_heading(f));
            Mark {
                at: spot(ring, f.pos.x, f.pos.y.min(0.0), 0.0),
                yaw: way.x.atan2(way.z),
            }
        };
        let mut marks = pair.map(mark);
        let shot = if look.hero == 1 {
            marks.swap(0, 1);
            shot.mirrored()
        } else {
            shot
        };
        let screen = [screen_width(), screen_height()];
        let theater = self.theater.as_mut()?;
        if self.round != m.round_no || ticks == 0.0 && m.game_time == 0 {
            self.round = m.round_no;
            theater.settle();
        }
        let framing = Framing {
            screen,
            shift: [
                look.shake[0] * 2.0 / screen[0],
                -look.shake[1] * 2.0 / screen[1],
            ],
            shadows: crate::lite::shadows(),
            smooth_edges: crate::lite::scale() >= 1.0,
            light: if m.pause.as_ref().is_some_and(|p| p.darken) {
                DARKENED
            } else {
                1.0
            },
        };
        let lens = theater.open(real, &marks, shot, framing);
        for f in m
            .fighters
            .iter()
            .filter(|f| !f.destroyed && !f.has_assert(asf::INVISIBLE))
        {
            let modelled =
                crate::model3d::is_3d(&f.def.id) && actor::act(theater, m, ring, f, ticks * TICK);
            if !modelled && (!f.is_helper || f.helper_player) && !f.has_assert(asf::NOSHADOW) {
                let lift = (1.0 + f.pos.y.min(0.0) / 220.0).max(0.35);
                theater.contact(
                    spot(ring, f.pos.x, 0.0, f.drift.side),
                    FEET * f.lscl.max(0.5) * lift,
                    0.5 * lift,
                );
            }
        }
        set_backdrop(theater.stage());
        let view = View::new(lens, ring.clone(), self.turned());
        self.turned = view.turned;
        Some(view)
    }
}
