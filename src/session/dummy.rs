use super::dummy_learn::PlayerModel;
use super::{Pilot, Session};
use ume_engine::input::k;
use ume_engine::matchs::Match;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum DummyPlan {
    #[default]
    Stand,
    Crouch,
    Jump,
    Guard,
    CrouchGuard,
    GuardRandom,
    Record,
    Playback,
    Learn,
}

impl DummyPlan {
    pub const ALL: [DummyPlan; 9] = [
        DummyPlan::Stand,
        DummyPlan::Crouch,
        DummyPlan::Jump,
        DummyPlan::Guard,
        DummyPlan::CrouchGuard,
        DummyPlan::GuardRandom,
        DummyPlan::Record,
        DummyPlan::Playback,
        DummyPlan::Learn,
    ];

    pub fn next(self) -> DummyPlan {
        let at = DummyPlan::ALL.iter().position(|p| *p == self).unwrap_or(0);
        DummyPlan::ALL[(at + 1) % DummyPlan::ALL.len()]
    }

    pub fn label_key(self) -> &'static str {
        match self {
            DummyPlan::Stand => "dummy.stand",
            DummyPlan::Crouch => "dummy.crouch",
            DummyPlan::Jump => "dummy.jump",
            DummyPlan::Guard => "dummy.guard",
            DummyPlan::CrouchGuard => "dummy.crouch_guard",
            DummyPlan::GuardRandom => "dummy.guard_random",
            DummyPlan::Record => "dummy.record",
            DummyPlan::Playback => "dummy.playback",
            DummyPlan::Learn => "dummy.learn",
        }
    }

    pub fn hud_label(self) -> &'static str {
        match self {
            DummyPlan::Stand => crate::i18n::tr3("PARADO", "STAND", "DE PIE"),
            DummyPlan::Crouch => crate::i18n::tr3("AGACHADO", "CROUCH", "AGACHADO"),
            DummyPlan::Jump => crate::i18n::tr3("PULANDO", "JUMP", "SALTANDO"),
            DummyPlan::Guard => crate::i18n::tr3("GUARDA", "GUARD", "DEFENSA"),
            DummyPlan::CrouchGuard => crate::i18n::tr3("GUARDA BAIXA", "LOW GUARD", "DEFENSA BAJA"),
            DummyPlan::GuardRandom => {
                crate::i18n::tr3("GUARDA RAND.", "RANDOM GUARD", "DEFENSA AZAR")
            }
            DummyPlan::Record => crate::i18n::tr3("GRAVANDO", "RECORDING", "GRABANDO"),
            DummyPlan::Playback => crate::i18n::tr3("REPLAY", "REPLAY", "REPETIR"),
            DummyPlan::Learn => crate::i18n::tr3("ADAPTATIVO", "ADAPTIVE", "ADAPTATIVO"),
        }
    }

    pub fn held_bits(self, facing: f32, airborne: bool, threatened: bool) -> u32 {
        let away = if facing >= 0.0 { k::L } else { k::R };
        let block = if threatened { away } else { 0 };
        match self {
            DummyPlan::Stand
            | DummyPlan::Record
            | DummyPlan::Playback
            | DummyPlan::Learn
            | DummyPlan::GuardRandom => 0,
            DummyPlan::Crouch => k::D,
            DummyPlan::Jump => {
                if airborne {
                    0
                } else {
                    k::U
                }
            }
            DummyPlan::Guard => block,
            DummyPlan::CrouchGuard => k::D | block,
        }
    }

    pub fn bits(self, m: &Match, fighter: usize, learner: &PlayerModel) -> u32 {
        let me = &m.fighters[fighter];
        let attacked = m
            .fighters
            .iter()
            .any(|f| f.side != me.side && f.alive && f.move_type == 'A');
        let threatened = attacked || !m.projectiles.is_empty();
        if self == DummyPlan::Playback {
            return super::dummy_tape::playback(me.facing);
        }
        if self == DummyPlan::Learn {
            return learner.counter_bits(me.facing);
        }
        if self == DummyPlan::GuardRandom {
            return DummyPlan::random_guard_bits(m.game_time, fighter, me.facing, threatened);
        }
        self.held_bits(me.facing, me.state_type == 'A', threatened)
    }

    // Deterministic pseudo-random guard: ~3/4 of threatened frames hold away,
    // the rest drop guard so the dummy leaves openings to punish.
    fn random_guard_bits(game_time: i64, fighter: usize, facing: f32, threatened: bool) -> u32 {
        if !threatened {
            return 0;
        }
        let away = if facing >= 0.0 { k::L } else { k::R };
        let roll = (game_time as u32)
            .wrapping_mul(1103515245)
            .wrapping_add(fighter as u32 * 12345);
        if (roll / 65536) % 4 != 0 {
            away
        } else {
            0
        }
    }
}

impl Session {
    pub fn dummy_plan(&self) -> Option<DummyPlan> {
        self.pilots.iter().find_map(|p| match p {
            Pilot::Dummy(plan) => Some(*plan),
            _ => None,
        })
    }

    pub fn set_dummy_plan(&mut self, plan: DummyPlan) {
        match plan {
            DummyPlan::Record => super::dummy_tape::start_recording(),
            _ => super::dummy_tape::stop_recording(),
        }
        for pilot in &mut self.pilots {
            if let Pilot::Dummy(current) = pilot {
                *current = plan;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cycling_visits_every_plan_and_wraps() {
        let mut plan = DummyPlan::default();
        let mut seen = vec![plan];
        for _ in 1..DummyPlan::ALL.len() {
            plan = plan.next();
            seen.push(plan);
        }
        assert_eq!(seen, DummyPlan::ALL);
        assert_eq!(plan.next(), DummyPlan::Stand);
    }

    #[test]
    fn guard_holds_away_from_the_rival_only_while_threatened() {
        assert_eq!(DummyPlan::Guard.held_bits(1.0, false, false), 0);
        assert_eq!(DummyPlan::Guard.held_bits(1.0, false, true), k::L);
        assert_eq!(DummyPlan::Guard.held_bits(-1.0, false, true), k::R);
        assert_eq!(
            DummyPlan::CrouchGuard.held_bits(-1.0, false, true),
            k::D | k::R
        );
        assert_eq!(DummyPlan::CrouchGuard.held_bits(1.0, false, false), k::D);
    }

    #[test]
    fn random_guard_is_idle_when_safe() {
        for t in 0..512i64 {
            assert_eq!(DummyPlan::random_guard_bits(t, 1, 1.0, false), 0);
            assert_eq!(DummyPlan::random_guard_bits(t, 1, -1.0, false), 0);
        }
    }

    #[test]
    fn random_guard_only_holds_away_from_the_rival() {
        for t in 0..512i64 {
            let right = DummyPlan::random_guard_bits(t, 1, 1.0, true);
            assert!(
                right == 0 || right == k::L,
                "facing right holds left: {right}"
            );
            let left = DummyPlan::random_guard_bits(t, 1, -1.0, true);
            assert!(left == 0 || left == k::R, "facing left holds right: {left}");
        }
    }

    #[test]
    fn random_guard_mixes_guarded_and_open_frames_deterministically() {
        let (mut guarded, mut open) = (0u32, 0u32);
        for t in 0..1024i64 {
            let bits = DummyPlan::random_guard_bits(t, 1, 1.0, true);
            assert_eq!(bits, DummyPlan::random_guard_bits(t, 1, 1.0, true));
            if bits == k::L {
                guarded += 1;
            } else {
                open += 1;
            }
        }
        assert!(guarded > 0 && open > 0, "needs guard frames and openings");
        assert!(guarded > open, "guard should dominate: {guarded} vs {open}");
    }

    #[test]
    fn jump_releases_up_in_the_air_so_every_landing_jumps_again() {
        assert_eq!(DummyPlan::Jump.held_bits(1.0, false, false), k::U);
        assert_eq!(DummyPlan::Jump.held_bits(1.0, true, false), 0);
        assert_eq!(DummyPlan::Stand.held_bits(1.0, false, true), 0);
        assert_eq!(DummyPlan::Crouch.held_bits(1.0, false, true), k::D);
    }

    #[test]
    fn every_plan_has_a_translated_label() {
        for plan in DummyPlan::ALL {
            assert_ne!(
                crate::i18n::t(plan.label_key()),
                plan.label_key(),
                "{plan:?}"
            );
        }
    }

    #[test]
    fn every_plan_has_a_distinct_short_hud_label() {
        let mut seen = std::collections::HashSet::new();
        for plan in DummyPlan::ALL {
            let label = plan.hud_label();
            assert!(!label.is_empty(), "{plan:?}");
            assert!(label.chars().count() <= 12, "{plan:?}: {label}");
            assert!(
                seen.insert(label),
                "duplicate HUD label for {plan:?}: {label}"
            );
        }
    }
}
