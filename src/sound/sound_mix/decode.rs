use super::Pcm;
use std::io::Cursor;
use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::errors::Error;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
pub fn decode(bytes: &[u8]) -> Option<Pcm> {
    let mss = MediaSourceStream::new(Box::new(Cursor::new(bytes.to_vec())), Default::default());
    let mut format = symphonia::default::get_probe()
        .probe(
            &Hint::new(),
            mss,
            FormatOptions::default(),
            MetadataOptions::default(),
        )
        .ok()?;
    let track = format.default_track(TrackType::Audio)?;
    let id = track.id;
    let params = track.codec_params.as_ref()?.audio()?;
    let mut dec = symphonia::default::get_codecs()
        .make_audio_decoder(params, &AudioDecoderOptions::default())
        .ok()?;
    let mut out = Pcm {
        rate: params.sample_rate.unwrap_or(22050),
        frames: vec![],
    };
    let mut samples: Vec<f32> = Vec::new();
    while let Ok(Some(packet)) = format.next_packet() {
        if packet.track_id != id {
            continue;
        }
        match dec.decode(&packet) {
            Ok(buf) => {
                let spec = buf.spec();
                out.rate = spec.rate();
                let ch = spec.channels().count().max(1);
                buf.copy_to_vec_interleaved(&mut samples);
                let count = samples.len() / ch;
                out.frames.reserve(count);
                if ch == 1 {
                    for &s in &samples {
                        out.frames.push([s, s]);
                    }
                } else {
                    for f in samples.chunks_exact(ch) {
                        out.frames.push([f[0], f[1]]);
                    }
                }
            }
            Err(Error::DecodeError(_)) => continue,
            Err(_) => break,
        }
    }
    (!out.frames.is_empty()).then_some(out)
}
