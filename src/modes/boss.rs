pub mod ascents;
pub mod catalog;
pub mod dialogue;
pub mod progression;
pub mod saga;
pub mod story;
pub mod text;
pub mod voices;

pub use catalog::{
    challenge_line, clean_id, dream_arena, final_arena, is_final_boss, phase_name, phases, profile, rite, rites, theft_rank,
    BossProfile, COURT_GUARD, FINAL_BOSSES,
};
pub use progression::BossProgression;
pub use text::LocalText;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dialogue_scripts_generate_all_boss_variants() {
        for kind in 0..=5 {
            for boss in FINAL_BOSSES {
                let s = dialogue::script(kind, "kaito", "Kaito", "Win", boss, boss, "Intro");
                assert!(!s.is_empty(), "kind {kind} boss {boss}");
            }
        }
    }
}
