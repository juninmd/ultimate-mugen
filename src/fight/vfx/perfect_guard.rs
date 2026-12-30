use super::quality;
use super::Vfx;
use crate::i18n::tr3;
use ume_engine::matchs::Match;

const GOLD: [f32; 3] = [1.0, 0.84, 0.25];
const WHITE: [f32; 3] = [1.0, 0.98, 0.9];

pub(super) fn on_perfect_guard(v: &mut Vfx, fighter: u32, healed: f32, meter: f32, m: &Match) {
    let Some(f) = m.fighters.iter().find(|f| f.id == fighter) else {
        return;
    };
    let (x, y, facing) = Vfx::chest_of(f);
    v.spark_burst(
        x,
        y,
        -facing,
        quality::count(18),
        5.5,
        GOLD,
        std::f32::consts::PI,
    );
    v.ring(x, y, 58.0, 0.34, 2.4, GOLD);
    v.ring(x, y, 30.0, 0.22, 1.6, WHITE);
    v.glow(x, y, 30.0, 0.24, GOLD);
    v.sheets.guard(x, y, 78.0, None);
    v.sheets.counter(x, y);
    v.light(x, y, 150.0, 0.38, GOLD);
    v.tag(
        x,
        y - 30.0,
        tr3("DEFESA PERFEITA", "JUST DEFEND", "DEFENSA PERFECTA"),
        GOLD,
    );
    v.float(
        x - facing * 12.0,
        y - 6.0,
        format!("+{healed:.0} HP"),
        5.6,
        [0.55, 1.0, 0.68],
    );
    v.float(
        x + facing * 12.0,
        y + 8.0,
        format!("+{meter:.0}"),
        5.2,
        [0.55, 0.85, 1.0],
    );
    if !crate::tweaks::current().flash_reduced() {
        v.flash_add(0.2);
    }
    v.chroma = v.chroma.max(0.15);
    v.trauma = (v.trauma + 0.08).min(0.7);
    v.sfx.push("perfect");
}

#[cfg(test)]
mod tests {
    use super::super::Vfx;
    use std::sync::Arc;
    use ume_engine::chardef::CharDef;
    use ume_engine::common::{common_def, flat_stage};
    use ume_engine::matchs::{Event, Match};

    fn bout() -> Match {
        let mut m = Match::new(common_def(), None, flat_stage());
        for side in 0..2 {
            m.add_player(Arc::new(CharDef::empty("guard")), side, 0, side as i32 + 1);
        }
        m.fighters[1].pos.x = 20.0;
        m.fighters[1].facing = -1.0;
        m
    }

    fn event(m: &Match) -> Event {
        Event::PerfectGuard {
            fighter: m.fighters[1].id,
            side: 1,
            healed: 15.0,
            meter: 120.0,
        }
    }

    #[test]
    fn a_perfect_guard_announces_itself_with_a_callout_rewards_and_sound() {
        let m = bout();
        let mut v = Vfx::new();
        v.event(&event(&m), &m);
        let texts: Vec<&str> = v.floats.iter().map(|f| f.text.as_str()).collect();
        let callout = crate::i18n::tr3("DEFESA PERFEITA", "JUST DEFEND", "DEFENSA PERFECTA");
        assert!(texts.contains(&callout), "{texts:?}");
        assert!(texts.contains(&"+15 HP"), "{texts:?}");
        assert!(texts.contains(&"+120"), "{texts:?}");
        assert!(!v.rings.is_empty() && !v.parts.is_empty());
        assert_eq!(v.sfx.last().copied(), Some("perfect"));
    }

    #[test]
    fn the_perfect_guard_effects_belong_to_the_player_when_the_defender_is_piloted() {
        let m = bout();
        let mut v = Vfx::new();
        v.human = vec![m.fighters[1].id];
        v.event(&event(&m), &m);
        assert!(v.rings.iter().any(|r| r.priority));
        assert!(v.floats.iter().all(|f| f.priority));
    }
}
