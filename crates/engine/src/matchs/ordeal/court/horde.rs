use super::*;

pub const ORDER_TICKS: i32 = 80;
const STRAGGLERS: usize = 1;
const LIGHT_LIFE: f32 = 130.0;
const HEAVY_LIFE: f32 = 340.0;
const VETERAN: f32 = 1.25;
const ARRIVAL_GAP: i32 = 24;
const OFF_VIEW: f32 = 34.0;
const ARRIVAL_ROOM: f32 = 150.0;
const EDGE: f32 = 44.0;
const ATTACK_TICKS: i32 = 150;
const BREATH_TICKS: i32 = 46;
const STAGGER_TICKS: i32 = 18;
const ATTACKERS: usize = 2;

impl Match {
    pub(super) fn send_waves(&mut self, court: &mut Court) {
        if court.order > 0 {
            court.order -= 1;
            if court.order == 0 {
                court.owed += court.sizes[usize::from(court.wave)];
                court.wave += 1;
            }
        } else if court.owed == 0 && court.wave < court.waves() && court.fighting() <= STRAGGLERS {
            court.order = ORDER_TICKS;
            let wave = court.wave + 1;
            self.events.push(Event::Ordeal(OrdealEvent::Sent { wave }));
        }
        court.gate = (court.gate - 1).max(0);
        if court.owed == 0 || court.gate > 0 {
            return;
        }
        let Some(slot) = court.recruit() else {
            return;
        };
        court.owed -= 1;
        court.gate = ARRIVAL_GAP;
        let guard = &mut court.guards[slot];
        guard.post = Post::Fighting;
        (guard.attack, guard.breath) = (0, 0);
        let (id, heavy) = (guard.id, guard.heavy);
        if let Some(i) = self.idx(id) {
            self.call_guard(i, heavy);
        }
    }

    fn call_guard(&mut self, i: usize, heavy: bool) {
        let veteran = if self.round_no > 1 { VETERAN } else { 1.0 };
        let f = &mut self.fighters[i];
        f.life_max = if heavy { HEAVY_LIFE } else { LIGHT_LIFE } * veteran;
        f.ikemen.standby = false;
        let hero = self.enemy(i, 0).map_or(0.0, |foe| self.fighters[foe].pos.x);
        let reach = self.view_w / 2.0 + OFF_VIEW;
        let last = self.arena_half - EDGE;
        let side = if self.random() < 0.5 { -1.0 } else { 1.0 };
        let mut x = (self.camera.x + side * reach).clamp(-last, last);
        if (x - hero).abs() < ARRIVAL_ROOM {
            x = (self.camera.x - side * reach).clamp(-last, last);
        }
        self.place_foe(i, x, 0.0);
    }

    pub(super) fn pick_attackers(&mut self, court: &mut Court, villain: usize) {
        let mut attacking = 0;
        let mut next: Option<(f32, usize)> = None;
        for slot in 0..court.count {
            let guard = &mut court.guards[slot];
            let Some(i) = self.idx(guard.id).filter(|_| guard.post == Post::Fighting) else {
                guard.attack = 0;
                continue;
            };
            let f = &self.fighters[i];
            if f.move_type == 'H' || f.state_type == 'L' {
                (guard.attack, guard.breath) = (0, STAGGER_TICKS);
            } else if guard.attack > 0 {
                guard.attack -= 1;
                if guard.attack == 0 {
                    guard.breath = BREATH_TICKS;
                }
                attacking += 1;
            } else if guard.breath > 0 {
                guard.breath -= 1;
            } else {
                let gap = (0..self.fighters.len())
                    .filter(|&foe| self.stands_against(foe, villain))
                    .map(|foe| (self.fighters[foe].pos.x - f.pos.x).abs())
                    .fold(f32::MAX, f32::min);
                if next.is_none_or(|(nearest, _)| gap < nearest) {
                    next = Some((gap, slot));
                }
            }
        }
        let allowed = ATTACKERS + usize::from(self.round_no > 1);
        if let Some((_, slot)) = next.filter(|_| attacking < allowed) {
            court.guards[slot].attack = ATTACK_TICKS;
        }
    }
}
