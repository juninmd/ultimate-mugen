use crate::audio::Audio;
use crate::sound_mix::{decode, Pcm};
use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;
use ume_engine::matchs::Match;

const FIGHTER_PREFIX: &str = "umf:";
static GAIN: AtomicU32 = AtomicU32::new(0x3f80_0000);
static BANKS: Mutex<Option<HashMap<String, Bank>>> = Mutex::new(None);

#[derive(Default)]
struct Bank {
    revision: u64,
    clips: BTreeMap<String, Pcm>,
}

pub fn set_gain(gain: f32) {
    GAIN.store(gain.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
}

fn gain() -> f32 {
    f32::from_bits(GAIN.load(Ordering::Relaxed))
}

fn move_key(command: &str) -> &str {
    let id = command
        .strip_prefix("m_")
        .or_else(|| command.strip_prefix("fin_"))
        .unwrap_or(command);
    id.strip_prefix("ex_").unwrap_or(id)
}

fn slice(spans: &[u8], ogg: &[u8]) -> Option<BTreeMap<String, Pcm>> {
    let spans: BTreeMap<String, (usize, usize)> = serde_json::from_slice(spans).ok()?;
    let whole = decode(ogg)?;
    let clip = |(id, (start, len)): (String, (usize, usize))| {
        let frames = whole.frames.get(start..start.checked_add(len)?)?;
        Some((
            id,
            Pcm {
                rate: whole.rate,
                frames: frames.to_vec(),
            },
        ))
    };
    Some(spans.into_iter().filter_map(clip).collect())
}

fn load(fighter: &str, revision: u64) -> Bank {
    let file = |name| ume_native::fighter_file(fighter, name);
    let clips = file("voice.json")
        .zip(file("voice.ogg"))
        .and_then(|(spans, ogg)| slice(&spans, &ogg));
    Bank {
        revision,
        clips: clips.unwrap_or_default(),
    }
}

fn with_clip(fighter: &str, id: &str, play: impl FnOnce(i32, &Pcm)) {
    let Ok(mut banks) = BANKS.lock() else { return };
    let banks = banks.get_or_insert_with(HashMap::new);
    let revision = ume_native::sprite_pack_revision(fighter);
    if banks
        .get(fighter)
        .is_none_or(|bank| bank.revision != revision)
    {
        banks.insert(fighter.to_string(), load(fighter, revision));
    }
    let found = banks[fighter]
        .clips
        .iter()
        .enumerate()
        .find(|(_, (clip, _))| *clip == id);
    if let Some((index, (_, pcm))) = found {
        play(index as i32, pcm);
    }
}

pub fn on_state_change(m: &Match, audio: &mut Audio, fighter: u32) {
    let Some(i) = m.idx(fighter) else { return };
    let f = &m.fighters[i];
    if f.state_no == 5400 {
        audio.sfx("guardbreak");
    }
    if gain() <= 0.0 || f.state_no < 1000 {
        return;
    }
    let Some(name) = f.def.id.strip_prefix(FIGHTER_PREFIX) else {
        return;
    };
    let Some(info) = f.def.movelist.iter().find(|mv| mv.state == f.state_no) else {
        return;
    };
    with_clip(name, move_key(&info.command), |index, pcm| {
        audio.play_clip(name, index, pcm, fighter, gain())
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(fighters)]
    #[test]
    fn every_built_in_voice_decodes_into_whole_clips() {
        let mut voiced = 0;
        for (id, _) in crate::registry::BUILTIN {
            let Some(spans) = ume_native::fighter_file(id, "voice.json") else {
                continue;
            };
            let named: BTreeMap<String, (usize, usize)> = serde_json::from_slice(&spans).unwrap();
            let bank = load(id, 0);
            assert_eq!(bank.clips.len(), named.len(), "{id} lost a clip");
            assert!(
                bank.clips.values().all(|pcm| pcm.frames.len() > 2000),
                "{id} has a clip that is too short"
            );
            voiced += 1;
        }
        assert!(voiced > 0);
    }

    #[test]
    fn a_fighter_without_a_voice_stays_silent() {
        with_clip("no_such_fighter", "gale", |_, _| panic!("nothing to play"));
        assert!(slice(br#"{"gale":[0,99999999]}"#, b"not an ogg").is_none());
    }

    #[test]
    fn move_commands_map_to_clip_ids() {
        assert_eq!(move_key("m_ex_gale"), "gale");
        assert_eq!(move_key("fin_finish"), "finish");
    }
}
