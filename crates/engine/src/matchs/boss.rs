use super::*;

pub const BOSS_LIFE_FACTOR: f32 = 50.0;
pub const BOSS_ATTACK_FACTOR: f32 = 10.0;
pub const BOSS_SPEED_FACTOR: u32 = 2;
pub const BOSS_MIN_TILES: u32 = 5;
pub const BOSS_SQUAD_MAX: usize = 20;
const BOSS_ROUND_TICKS: i32 = 20 * 60 * 60;
const SQUAD_FRONT_X: f32 = -190.0;
const SQUAD_STEP: f32 = 30.0;
const BOSS_SPAWN_X: f32 = 230.0;
const BOSS_EDGE_ROOM: f32 = 30.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BossRules {
    pub id: u32,
    pub speed: u32,
    pub phase: u8,
    pub bars: u32,
    pub stun: u32,
}

impl Match {
    pub fn enable_boss(&mut self) -> bool {
        let Some(boss) = self
            .root_indices()
            .into_iter()
            .find(|&i| self.fighters[i].side == 1)
        else {
            return false;
        };
        self.enable_power_arena();
        self.place_boss_bean();
        let squad: Vec<usize> = self
            .root_indices()
            .into_iter()
            .filter(|&i| self.fighters[i].side == 0)
            .collect();
        self.arena_half = super::BOSS_ARENA_HALF_WIDTH;
        self.stage.bound_left = -self.arena_half;
        self.stage.bound_right = self.arena_half;
        self.timer = BOSS_ROUND_TICKS;
        self.round_ticks = BOSS_ROUND_TICKS;
        self.rounds_to_win = 1;
        for (k, &i) in squad.iter().enumerate() {
            let f = &mut self.fighters[i];
            f.pos.x = SQUAD_FRONT_X - k as f32 * SQUAD_STEP;
            f.facing = 1.0;
        }
        let f = &mut self.fighters[boss];
        f.life_max *= BOSS_LIFE_FACTOR;
        f.life = f.life_max;
        f.attack_mul *= BOSS_ATTACK_FACTOR;
        f.power = f.power_max;
        f.pos.x = BOSS_SPAWN_X;
        f.facing = -1.0;
        self.boss = Some(BossRules {
            id: f.id,
            speed: BOSS_SPEED_FACTOR,
            phase: 0,
            bars: boss_bars(f.life, f.life_max),
            stun: 0,
        });
        self.update_camera();
        true
    }

    pub fn boss_index(&self) -> Option<usize> {
        self.boss.and_then(|rules| self.idx(rules.id))
    }

    pub(super) fn absorb_boss_hit(
        &mut self,
        a: usize,
        d: usize,
        hd: &HitDefData,
        at: (f32, f32),
        proj: Option<(i32, f32)>,
        guarded: bool,
    ) -> bool {
        if self
            .boss
            .is_none_or(|rules| rules.id != self.fighters[d].id)
        {
            return false;
        }
        let dmg = self.plain_damage(a, d, hd, guarded);
        self.shrug_off(a, d, hd, at, proj, guarded, dmg)
    }

    pub(super) fn plain_damage(&self, a: usize, d: usize, hd: &HitDefData, guarded: bool) -> f32 {
        let attack = self
            .idx(self.fighters[a].root)
            .map(|r| self.fighters[r].effective_attack())
            .unwrap_or(1.0);
        let base = if guarded { hd.guard_damage } else { hd.damage };
        let dmg = (base * attack / self.fighters[d].exposed_defence().max(0.01)).round();
        if base > 0.0 {
            dmg.max(1.0)
        } else {
            dmg
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn shrug_off(
        &mut self,
        a: usize,
        d: usize,
        hd: &HitDefData,
        at: (f32, f32),
        proj: Option<(i32, f32)>,
        guarded: bool,
        dmg: f32,
    ) -> bool {
        let aroot = self.fighters[a].root;
        if self.fighters[d].life - dmg <= 0.0 {
            let f = &mut self.fighters[d];
            f.life = f.life.min(1.0);
            return false;
        }
        let attacker_id = self.fighters[a].id;
        {
            let fd = &mut self.fighters[d];
            fd.life -= dmg;
            fd.received_damage += dmg;
            fd.received_hits += 1;
            fd.last_hit_by = Some(attacker_id);
            fd.hit_shake = 0;
        }
        let gt = self.game_time;
        if let Some((pid, _)) = proj {
            self.fighters[a]
                .proj_contacts
                .push((if guarded { 'g' } else { 'h' }, pid, gt));
        } else {
            let fa = &mut self.fighters[a];
            fa.move_contact = 1;
            if guarded {
                fa.move_guarded = 1;
            } else {
                fa.move_hit = 1;
                fa.hit_count += hd.num_hits;
            }
            fa.hit_pause = if guarded {
                hd.guard_pause_p1
            } else {
                hd.pause_p1
            };
        }
        self.add_power(
            a,
            if guarded {
                hd.guard_get_power
            } else {
                hd.get_power
            },
        );
        let did = self.fighters[d].id;
        if let Some(r) = self.idx(aroot) {
            let fr = &mut self.fighters[r];
            let chained = fr.combo_target == Some(did) && fr.combo_timer > 0;
            fr.combo_count = if chained { fr.combo_count + 1 } else { 1 };
            fr.combo_damage = if chained { fr.combo_damage + dmg } else { dmg };
            fr.combo_target = Some(did);
            fr.combo_timer = COMBO_WINDOW;
        }
        let heavy = !guarded && (hd.animtype >= 2 || dmg >= 70.0);
        if guarded {
            self.spawn_spark(
                a,
                hd.guard_spark_no,
                hd.guard_spark_own,
                at.0,
                at.1,
                true,
                false,
                hd.spark_scale,
            );
            if let Some(s) = hd.guard_sound {
                self.sound(a, s.0, s.1, s.2, Some("guard"));
            }
        } else {
            self.spawn_spark(
                a,
                hd.spark_no,
                hd.spark_own,
                at.0,
                at.1,
                false,
                heavy,
                hd.spark_scale,
            );
            if let Some(s) = hd.hit_sound {
                self.sound(
                    a,
                    s.0,
                    s.1,
                    s.2,
                    Some(if heavy { "hitheavy" } else { "hit" }),
                );
            }
        }
        let aside = self.fighters[a].side;
        if self.first_attack.is_none() {
            self.first_attack = Some(aside);
        }
        let attacker = self.idx(aroot).unwrap_or(a);
        self.events.push(Event::Hit {
            attacker_side: aside,
            defender_side: self.fighters[d].side,
            damage: dmg,
            guarded,
            heavy,
            attacker,
            defender: d,
        });
        true
    }

    pub(super) fn boss_step(&mut self) {
        self.boss_phase_step();
        self.boss_stun_step();
        self.boss_extra_steps();
        self.hold_boss_on_map();
    }

    fn hold_boss_on_map(&mut self) {
        let edge = self.arena_half - BOSS_EDGE_ROOM;
        let Some(i) = self.boss_index() else { return };
        let f = &mut self.fighters[i];
        if f.pos.x.abs() > edge {
            f.pos.x = f.pos.x.clamp(-edge, edge);
            f.pos.y = f.pos.y.min(0.0);
        }
    }

    fn boss_extra_steps(&mut self) {
        let Some(rules) = self.boss else { return };
        let Some(i) = self.idx(rules.id) else { return };
        if self.fighters[i].alive {
            let f = &mut self.fighters[i];
            f.power = f.power_max;
        }
        if self.round_state != 2 || self.pause.is_some() {
            return;
        }
        for _ in 1..rules.speed {
            if self
                .idx(rules.id)
                .is_none_or(|i| !boss_free(&self.fighters[i]))
            {
                return;
            }
            self.detect_hits();
            let Some(i) = self.idx(rules.id).filter(|&i| boss_free(&self.fighters[i])) else {
                return;
            };
            let f = &mut self.fighters[i];
            if !f.has_assert(asf::ANIMFREEZE) {
                f.advance_anim();
            }
            self.run_states(i);
            let Some(i) = self.idx(rules.id) else { return };
            self.physics_step(i);
            let f = &mut self.fighters[i];
            f.state_time += 1;
            for counter in [
                &mut f.move_contact,
                &mut f.move_hit,
                &mut f.move_guarded,
                &mut f.move_countered,
            ] {
                if *counter > 0 {
                    *counter += 1;
                }
            }
        }
    }
}

fn boss_free(f: &Fighter) -> bool {
    f.alive && f.life > 0.0 && f.hit_pause == 0 && f.hit_shake == 0 && f.move_type != 'H'
}
