use super::SR;
use std::f32::consts::PI;

pub const KINDS: &[(&str, u32)] = &[
    ("moto", 1),
    ("siren", 1),
    ("bark", 1),
    ("meow", 1),
    ("monkey", 1),
    ("moo", 1),
    ("squeak", 1),
    ("coo", 1),
    ("caw", 1),
    ("drone", 1),
    ("splat", 1),
    ("thunder", 1),
    ("gust", 1),
    ("quake", 1),
    ("bell", 1),
];

struct Tape {
    out: Vec<f32>,
    seed: u32,
}

#[derive(Clone, Copy)]
enum Wave {
    Sine,
    Saw,
    Square,
}

impl Tape {
    fn new(seconds: f32) -> Tape {
        Tape {
            out: vec![0.0; (seconds * SR as f32) as usize],
            seed: 0x2F6E_2B1D,
        }
    }

    fn hiss(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed as f32 / u32::MAX as f32 * 2.0 - 1.0
    }

    fn note(&mut self, at: f32, length: f32, gain: f32, wave: Wave, pitch: impl Fn(f32) -> f32) {
        let (from, count) = ((at * SR as f32) as usize, (length * SR as f32) as usize);
        let mut turn = 0.0f32;
        for i in 0..count {
            let Some(slot) = self.out.get_mut(from + i) else {
                return;
            };
            let t = i as f32 / count as f32;
            turn = (turn + pitch(t) / SR as f32).fract();
            let value = match wave {
                Wave::Sine => (turn * 2.0 * PI).sin(),
                Wave::Saw => turn * 2.0 - 1.0,
                Wave::Square => {
                    if turn < 0.5 {
                        1.0
                    } else {
                        -1.0
                    }
                }
            };
            *slot += value * gain * (t / 0.06).min(1.0) * ((1.0 - t) / 0.25).min(1.0);
        }
    }

    fn noise(&mut self, at: f32, length: f32, gain: f32, tone: impl Fn(f32) -> f32) {
        let (from, count) = ((at * SR as f32) as usize, (length * SR as f32) as usize);
        let mut held = 0.0f32;
        for i in 0..count {
            let t = i as f32 / count as f32;
            let grit = self.hiss();
            held += (grit - held) * tone(t).clamp(0.002, 1.0);
            let Some(slot) = self.out.get_mut(from + i) else {
                return;
            };
            *slot += held * gain * (t / 0.05).min(1.0) * (1.0 - t).powf(1.4);
        }
    }

    fn done(mut self) -> Vec<f32> {
        let peak = self.out.iter().fold(0.01f32, |top, v| top.max(v.abs()));
        let scale = 0.62 / peak.max(0.62);
        self.out.iter_mut().for_each(|v| *v *= scale);
        self.out
    }
}

fn backfire(tape: &mut Tape) {
    for (k, at) in [0.0, 0.07, 0.13, 0.2, 0.3].into_iter().enumerate() {
        let base = 74.0 + k as f32 * 9.0;
        tape.note(at, 0.09, 0.4, Wave::Saw, |t| base * (1.0 - 0.4 * t));
        tape.noise(at, 0.07, 1.3, |t| 0.4 - 0.35 * t);
    }
}

pub fn render(kind: &str) -> Vec<f32> {
    let mut tape = Tape::new(match kind {
        "thunder" | "quake" => 1.6,
        "gust" => 1.8,
        "siren" => 0.9,
        "moo" => 0.9,
        _ => 0.5,
    });
    match kind {
        "moto" => backfire(&mut tape),
        "siren" => {
            tape.note(0.0, 0.42, 0.24, Wave::Square, |t| 640.0 + 420.0 * t);
            tape.note(0.43, 0.42, 0.24, Wave::Square, |t| 1060.0 - 420.0 * t);
        }
        "bark" => {
            for at in [0.0, 0.2] {
                tape.note(at, 0.13, 0.4, Wave::Saw, |t| 430.0 - 220.0 * t);
                tape.noise(at, 0.1, 0.7, |_| 0.3);
            }
        }
        "meow" => tape.note(0.0, 0.46, 0.34, Wave::Saw, |t| {
            520.0 + 340.0 * (t * PI).sin()
        }),
        "monkey" => {
            for k in 0..4 {
                let base = 520.0 + k as f32 * 90.0;
                tape.note(k as f32 * 0.11, 0.09, 0.4, Wave::Sine, |t| base + 260.0 * t);
            }
        }
        "moo" => {
            tape.note(0.0, 0.86, 0.36, Wave::Saw, |t| {
                112.0 + 34.0 * (t * PI).sin()
            });
            tape.note(0.0, 0.86, 0.3, Wave::Sine, |t| {
                224.0 + 68.0 * (t * PI).sin()
            });
        }
        "squeak" => {
            for at in [0.0, 0.1, 0.17] {
                tape.note(at, 0.06, 0.2, Wave::Sine, |t| 2300.0 + 900.0 * t);
            }
        }
        "coo" => tape.note(0.0, 0.42, 0.34, Wave::Sine, |t| {
            300.0 + 46.0 * (t * 9.0 * PI).sin()
        }),
        "caw" => {
            tape.note(0.0, 0.26, 0.26, Wave::Saw, |t| 620.0 - 180.0 * t);
            tape.noise(0.0, 0.26, 0.6, |_| 0.5);
        }
        "drone" => tape.note(0.0, 0.46, 0.1, Wave::Square, |t| {
            196.0 + 10.0 * (t * 12.0 * PI).sin()
        }),
        "splat" => {
            tape.noise(0.0, 0.16, 1.4, |t| 0.5 - 0.45 * t);
            tape.note(0.0, 0.12, 0.4, Wave::Sine, |t| 260.0 - 180.0 * t);
        }
        "thunder" => {
            tape.noise(0.0, 0.2, 1.6, |_| 0.6);
            tape.noise(0.08, 1.5, 3.4, |t| 0.05 - 0.04 * t);
        }
        "gust" => tape.noise(0.0, 1.8, 1.8, |t| 0.02 + 0.1 * (t * PI).sin()),
        "quake" => {
            tape.noise(0.0, 1.5, 4.0, |_| 0.016);
            tape.note(0.0, 1.4, 0.4, Wave::Sine, |t| 46.0 - 12.0 * t);
        }
        _ => {
            for at in [0.0, 0.16] {
                tape.note(at, 0.3, 0.26, Wave::Sine, |_| 1760.0);
                tape.note(at, 0.2, 0.12, Wave::Sine, |_| 2637.0);
            }
        }
    }
    tape.done()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_street_sound_is_heard_and_never_clips() {
        for (kind, _) in KINDS {
            let sound = render(kind);
            let peak = sound.iter().fold(0.0f32, |top, v| top.max(v.abs()));
            assert!((0.05..=0.7).contains(&peak), "{kind} {peak}");
        }
    }
}
