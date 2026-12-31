use crate::audio::{Audio, SoundOpts};
use ume_engine::matchs::Match;
use ume_native::AWAKENING_SOUND;

pub(super) fn play_sound(m: &Match, audio: &mut Audio, fighter: u32) {
    let Some(f) = m.fighters.iter().find(|f| f.id == fighter) else {
        return;
    };
    let (group, index) = AWAKENING_SOUND;
    let Some(wav) = f.def.sounds.get(&AWAKENING_SOUND) else {
        return;
    };
    audio.sample(
        &f.def.id,
        group,
        index,
        Some(wav),
        SoundOpts {
            owner: fighter,
            channel: 4,
            ..Default::default()
        },
    );
}
