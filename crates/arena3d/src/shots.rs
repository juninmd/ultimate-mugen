use crate::angles::{heading, wrap};
use crate::event::EventKind;
use crate::fighter::Fighter;
use crate::hits::{land, Source};
use crate::moves::{ShotKind, ARENA_RADIUS, FIGHTER_HEIGHT, FIGHTER_RADIUS, PILLAR_RADIUS};
use crate::ring::{Ring, Shot};
use crate::world::{Pillar, STEP};

const HOMING_CONE: f32 = 1.2;

impl Ring {
    pub(crate) fn shoot(&mut self, owner: &Fighter, rival: &Fighter, kind: ShotKind) {
        let angle = owner.bearing(rival);
        let [x, z] = heading(angle);
        self.serial += 1;
        self.shots.push(Shot { id: self.serial, kind, owner: owner.id, at: [owner.x + x, owner.y, owner.z + z], angle, life: kind.spec().life, spent: false });
        self.emit(EventKind::Shoot(kind), owner.id);
    }

    pub(crate) fn fly_all(&mut self, fighters: &mut [Fighter; 2], pillars: &mut [Pillar]) {
        let mut index = 0;
        while index < self.shots.len() {
            let mut shot = self.shots[index];
            if self.fly(&mut shot, fighters, pillars) {
                self.shots[index] = shot;
                index += 1;
            } else {
                self.emit(EventKind::Fizzle { kind: shot.kind, at: shot.at }, shot.owner);
                self.shots.remove(index);
            }
        }
    }

    fn fly(&mut self, shot: &mut Shot, fighters: &mut [Fighter; 2], pillars: &mut [Pillar]) -> bool {
        let spec = shot.kind.spec();
        let [first, second] = fighters;
        let (owner, target) = if shot.owner == 0 { (first, second) } else { (second, first) };
        shot.life -= STEP;
        let want = wrap((target.x - shot.at[0]).atan2(target.z - shot.at[2]) - shot.angle);
        if want.abs() < HOMING_CONE {
            shot.angle += want.clamp(-spec.homing * STEP, spec.homing * STEP);
        }
        let [x, z] = heading(shot.angle);
        shot.at[0] += x * spec.speed * STEP;
        shot.at[2] += z * spec.speed * STEP;
        for pillar in pillars.iter_mut() {
            let away = (pillar.x - shot.at[0]).hypot(pillar.z - shot.at[2]);
            if !pillar.standing() || away > spec.radius * 0.6 + PILLAR_RADIUS {
                continue;
            }
            pillar.crack(self, spec.pillar);
            if shot.kind == ShotKind::Wave {
                return false;
            }
        }
        let near = (target.x - shot.at[0]).hypot(target.z - shot.at[2]) < spec.radius + FIGHTER_RADIUS;
        let level = target.y < shot.at[1] + spec.height && target.y + FIGHTER_HEIGHT > shot.at[1];
        if near && level && !shot.spent {
            let source = Source { at: [shot.at[0], shot.at[2]], angle: shot.angle, melee: false };
            shot.spent = land(self, owner, target, &spec.hit, &source);
            if shot.spent && shot.kind == ShotKind::Wave {
                return false;
            }
        }
        shot.life > 0.0 && shot.at[0].hypot(shot.at[2]) <= ARENA_RADIUS + 1.5
    }
}
