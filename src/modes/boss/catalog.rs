use crate::stages::finale::{self, Arena};
use ume_engine::matchs::Rite;

pub use super::text::LocalText;

#[derive(Clone, Copy, Debug)]
pub struct BossTuning {
    pub life: f32,
    pub attack: f32,
    pub defence: f32,
    pub speed: f32,
    pub meter_regen: f32,
    pub life_regen: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct BossPhase {
    pub name: LocalText,
    pub life_mul: f32,
    pub attack_mul: f32,
    pub defence_mul: f32,
    pub ai: u8,
}

#[derive(Clone, Copy, Debug)]
pub struct BossLines {
    pub prefight: LocalText,
    pub taunt: LocalText,
    pub awakening: LocalText,
    pub phase2_goad: LocalText,
    pub climax: LocalText,
    pub phase3_goad: LocalText,
    pub defeat: LocalText,
    pub last_words: LocalText,
    pub reply: LocalText,
    pub ending_a: LocalText,
    pub ending_b: LocalText,
}

#[derive(Clone, Copy, Debug)]
pub struct BossProfile {
    pub id: &'static str,
    pub short_name: &'static str,
    pub epithet: LocalText,
    pub mechanic: LocalText,
    pub stage_theme: &'static str,
    pub tuning: BossTuning,
    pub phases: &'static [BossPhase],
    pub lines: BossLines,
}

const fn lt(pt: &'static str, en: &'static str, es: &'static str) -> LocalText {
    LocalText::new(pt, en, es)
}

const fn ph(
    name: LocalText,
    life_mul: f32,
    attack_mul: f32,
    defence_mul: f32,
    ai: u8,
) -> BossPhase {
    BossPhase {
        name,
        life_mul,
        attack_mul,
        defence_mul,
        ai,
    }
}

mod challengers;
mod original;

pub const COURT_GUARD: [&str; 2] = ["npc_phantom", "npc_colossus"];

pub const FINAL_BOSSES: [&str; 9] = [
    "oboro", "garan", "valdric", "suzume", "sylene", "kaname", "marlow", "byakuren", "shion",
];

const BODY_THIEVES: [&str; 2] = ["oboro", "suzume"];
const PHASES_OF_A_THEFT: usize = 3;

const RITES: [(&str, &[Rite]); 9] = [
    ("oboro", &[Rite::Tempest]),
    ("garan", &[Rite::Caldera]),
    ("marlow", &[Rite::Deck]),
    ("valdric", &[Rite::Court, Rite::Throne]),
    ("sylene", &[Rite::Whiteout]),
    ("shion", &[Rite::Moonless]),
    ("suzume", &[Rite::Mirage]),
    ("kaname", &[Rite::Toll]),
    ("byakuren", &[Rite::Bloom]),
];

pub fn clean_id(id: &str) -> &str {
    id.strip_prefix("umf:").unwrap_or(id)
}

fn all() -> impl Iterator<Item = &'static BossProfile> {
    original::PROFILES
        .iter()
        .chain(challengers::PROFILES.iter())
}

pub fn profile(id: &str) -> Option<&'static BossProfile> {
    let id = clean_id(id);
    all().find(|p| p.id == id)
}

pub fn is_final_boss(id: &str, flagged: bool) -> bool {
    let id = clean_id(id);
    FINAL_BOSSES.contains(&id) || flagged && !id.starts_with("npc_")
}

pub fn theft_rank(id: &str) -> Option<usize> {
    let favourite = BODY_THIEVES.iter().position(|&thief| thief == clean_id(id));
    (phases(id) >= PHASES_OF_A_THEFT).then(|| favourite.unwrap_or(BODY_THIEVES.len()))
}

pub fn phases(boss: &str) -> usize {
    profile(boss).map_or(1, |p| p.phases.len())
}

pub fn boss_stage(boss: &str) -> &'static str {
    profile(boss).map_or("spirit", |p| p.stage_theme)
}

pub fn phase_name(boss: &str, phase: usize) -> Option<LocalText> {
    profile(boss)?
        .phases
        .get(phase.saturating_sub(1))
        .map(|p| p.name)
}

pub fn challenge_line(boss: &str) -> String {
    let Some(p) = profile(boss) else {
        return String::new();
    };
    let phases = p.phases.len();
    let label = if phases > 1 {
        crate::i18n::tr3(
            &format!("{phases} fases"),
            &format!("{phases} phases"),
            &format!("{phases} fases"),
        )
        .to_string()
    } else {
        crate::i18n::tr3("1 fase", "1 phase", "1 fase").to_string()
    };
    format!(
        "{} · {} · {label}",
        p.epithet.shown(),
        crate::i18n::stage_names::shown(final_arena(boss, 1).name)
    )
}

pub fn rites(boss: &str) -> &'static [Rite] {
    let id = clean_id(boss);
    RITES
        .iter()
        .find(|(owner, _)| *owner == id)
        .map_or(&[], |&(_, rites)| rites)
}

pub fn rite(boss: &str, phase: usize) -> Option<Rite> {
    let own = rites(boss);
    let before = phases(boss) - own.len();
    let step = phase.checked_sub(before + 1)?;
    own.get(step.min(own.len().saturating_sub(1))).copied()
}

const LAST_HALL: usize = 3;

pub fn final_arena(boss: &str, phase: usize) -> Arena {
    match rite(boss, phase) {
        Some(Rite::Tempest) => finale::STORM_EYE,
        Some(Rite::Caldera) => finale::CALDERA,
        Some(Rite::Deck) => finale::GHOST_DECK,
        Some(Rite::Court) => finale::IRON_COURT,
        Some(Rite::Throne) => finale::CROWN_FALL,
        Some(Rite::Whiteout) => finale::WHITE_COURT,
        Some(Rite::Moonless) => finale::MOONLESS_SHRINE,
        Some(Rite::Mirage) => finale::MIRROR_GARDEN,
        Some(Rite::Toll) => finale::BELL_FIELD,
        Some(Rite::Bloom) => finale::PETAL_EYE,
        None => hall(boss, phase),
    }
}

pub fn dream_arena(boss: &str) -> Arena {
    hall(boss, LAST_HALL)
}

fn hall(boss: &str, phase: usize) -> Arena {
    let phase_index = phase.clamp(1, LAST_HALL) - 1;
    match clean_id(boss) {
        "garan" => finale::ASH,
        "valdric" => finale::CROWN,
        "suzume" => [finale::LOTUS, finale::LOTUS_CRIMSON, finale::LOTUS_SPECTRAL][phase_index],
        "sylene" => finale::FROZEN_CROWN,
        "kaname" => finale::FROST_SANCTUM,
        "marlow" => finale::TEMPEST_DECK,
        "byakuren" => finale::PETAL_SANCTUM,
        "shion" => finale::BLACK_MOON_ALTAR,
        "oboro" => [finale::MOON, finale::SUN, finale::VOID][phase_index],
        _ => [finale::MOON, finale::SUN, finale::VOID][phase_index],
    }
}

#[cfg(test)]
mod tests;
