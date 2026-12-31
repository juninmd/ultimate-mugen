use super::toml_config::build_egg;
use super::FightTracker;
use crate::audio::Audio;
use ume_engine::fighter::Fighter;
use ume_engine::matchs::Match;
use ume_engine::speech::Moment;

const LOW_LIFE: f32 = 0.3;

fn moment_of(
    m: &Match,
    f: &Fighter,
    side: usize,
    tr: &mut FightTracker,
) -> Option<(Moment, usize)> {
    if m.round_state != 2 || !f.alive {
        return None;
    }
    if f.form > tr.prev_form[side] {
        return Some((Moment::Transform, usize::from(f.form) - 1));
    }
    if f.taunts_in(f.state_no) && !f.taunts_in(tr.prev_state[side]) {
        return Some((Moment::Taunt, m.game_time as usize));
    }
    let low = f.life_max > 0.0 && f.life / f.life_max <= LOW_LIFE;
    if low && !tr.spoken_low[side] {
        tr.spoken_low[side] = true;
        return Some((Moment::LowLife, 0));
    }
    None
}

pub(super) fn check(m: &Match, tr: &mut FightTracker, audio: &mut Audio) {
    if m.training {
        return;
    }
    let lang = crate::i18n::get().code();
    for side in 0..2 {
        let Some(f) = m
            .roots()
            .find(|f| f.side == side)
            .filter(|f| !f.base_def.speech.is_empty())
        else {
            continue;
        };
        let Some((moment, pick)) = moment_of(m, f, side, tr) else {
            continue;
        };
        let Some(line) = f.base_def.speech.say(moment, lang, pick) else {
            continue;
        };
        let color = f.base_def.color.map(|c| f32::from(c) / 255.0);
        let egg = build_egg(
            "speech",
            "",
            &f.base_def.display_name,
            line,
            "",
            color,
            side,
        );
        tr.say_over(egg, audio, "easter_banter");
    }
}
