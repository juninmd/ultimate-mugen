use super::naming::{self, Technique};
use crate::gfx::*;
use crate::render::{Gfx, PlacedSprite};
use std::sync::Arc;
use ume_engine::chardef::{CharDef, StateDef};
use ume_engine::fighter::Fighter;
use ume_engine::matchs::BASE_H;

const PAID: f32 = 500.0;
const FIRST_POWER_STATE: i32 = 200;

pub(super) struct Listed {
    pub state: i32,
    pub technique: Technique,
    pub name: String,
}

pub(super) struct Repertoire {
    pub def: Arc<CharDef>,
    pub moves: Vec<Listed>,
}

fn entry_of(state: &StateDef) -> impl Iterator<Item = (&str, i32)> {
    state
        .controllers
        .iter()
        .filter(|c| c.kind == "changestate")
        .filter_map(|c| {
            let target = c.param("value")?.raw.trim().parse::<i32>().ok()?;
            Some((c.label.as_str(), target))
        })
}

fn spoken(label: &str) -> &str {
    match label.split_once(',') {
        Some((state, name)) if state.trim().to_ascii_lowercase().starts_with("state") => {
            name.trim()
        }
        _ => label.trim(),
    }
}

impl Repertoire {
    pub fn of(def: &Arc<CharDef>) -> Self {
        let mut moves: Vec<Listed> = Vec::new();
        let mut list = |state: i32, name: &str| {
            let Some(technique) = naming::technique_called(name) else {
                return;
            };
            if state >= FIRST_POWER_STATE && !moves.iter().any(|known| known.state == state) {
                moves.push(Listed {
                    state,
                    technique,
                    name: spoken(name).to_string(),
                });
            }
        };
        for mv in def
            .movelist
            .iter()
            .filter(|mv| mv.state > 0 && (mv.cost >= PAID || mv.drain))
        {
            list(mv.state, &mv.name);
        }
        for mv in def.movelist.iter().filter(|mv| mv.state < 0) {
            if let Some(state) = ume_engine::move_cost::target_state(&def.states, &mv.command) {
                list(state, &mv.name);
            }
        }
        for (label, state) in def
            .states
            .iter()
            .filter(|(id, _)| **id < 0)
            .flat_map(|(_, state)| entry_of(state))
        {
            list(state, label);
        }
        Repertoire {
            def: def.clone(),
            moves,
        }
    }
}

struct Pose {
    key: (i32, i32),
    until: f32,
    shift: Vec2,
    flip: bool,
}

pub(super) struct Actor {
    def: Arc<CharDef>,
    remap: Vec<((i32, i32), (i32, i32))>,
    poses: Vec<Pose>,
    size: Vec2,
}

impl Actor {
    pub fn cast(f: &Fighter, anim: i32) -> Option<Self> {
        let def = &f.anim_def;
        let mut clock = 0.0;
        let mut poses = Vec::new();
        for frame in def
            .anims
            .get(&anim)
            .or_else(|| def.anims.get(&0))
            .into_iter()
            .flat_map(|anim| &anim.frames)
        {
            clock += frame.time.clamp(1, 60) as f32;
            let key = (frame.group, frame.index);
            if def
                .sprites
                .get(&key)
                .is_some_and(|sprite| sprite.width > 4.0)
            {
                poses.push(Pose {
                    key,
                    until: clock,
                    shift: vec2(frame.x, frame.y),
                    flip: frame.flip_h,
                });
            }
        }
        if poses.is_empty() {
            return (anim != 0).then(|| Actor::cast(f, 0)).flatten();
        }
        let tall = crate::cinematic::standing_height(f).clamp(20.0, BASE_H * 1.5);
        Some(Actor {
            def: def.clone(),
            remap: f.remap.clone(),
            poses,
            size: vec2(def.scale_x, def.scale_y) * f.lscl / tall,
        })
    }

    fn pose_at(&self, phase: f32) -> &Pose {
        let total = self.poses.last().map_or(1.0, |pose| pose.until);
        let at = phase.clamp(0.0, 0.999) * total;
        self.poses
            .iter()
            .find(|pose| pose.until > at)
            .unwrap_or(&self.poses[self.poses.len() - 1])
    }

    pub fn place(
        &self,
        g: &mut Gfx,
        phase: f32,
        feet: Vec2,
        tall: f32,
        flip: bool,
    ) -> Option<PlacedSprite> {
        let pose = self.pose_at(phase);
        let sprite = self.def.sprites.get(&pose.key)?;
        let tex = g.sprite_tex(&self.def, pose.key, &self.remap)?;
        let k = self.size * tall;
        let flip = flip != pose.flip;
        let side = if flip { -1.0 } else { 1.0 };
        let axis = if flip {
            sprite.width - sprite.axis_x
        } else {
            sprite.axis_x
        };
        let at = feet
            + vec2(
                side * pose.shift.x * k.x - axis * sprite.scale * k.x,
                (pose.shift.y - sprite.axis_y * sprite.scale) * k.y,
            );
        Some(PlacedSprite {
            tex,
            at,
            size: vec2(sprite.width * k.x, sprite.height * k.y) * sprite.scale,
            flip,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::spoken;

    #[test]
    fn a_script_label_loses_its_state_number_and_a_plain_name_stays_whole() {
        assert_eq!(spoken("State -1, Cho Genkidama"), "Cho Genkidama");
        assert_eq!(
            spoken("Kamehameha, the last one"),
            "Kamehameha, the last one"
        );
    }
}
