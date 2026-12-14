use super::themes::{Drums, Lead, Theme};

const HARMONIC: &[i32] = &[0, 2, 3, 5, 7, 8, 11, 12];
const PHRYGIAN: &[i32] = &[0, 1, 3, 5, 7, 8, 12];
const MINOR: &[i32] = &[0, 2, 3, 5, 7, 8, 10, 12];
const DOUBLE_HARM: &[i32] = &[0, 1, 4, 5, 7, 8, 11, 12];

pub const EPIC: [Theme; 5] = [
    Theme { bpm: 156.0, scale: HARMONIC, root: 36, prog: [0, 0, 8, 8, 5, 5, 7, 7], drums: Drums::March, lead: Lead::Saw, pad: true },
    Theme { bpm: 164.0, scale: MINOR, root: 38, prog: [0, 8, 3, 10, 0, 8, 7, 10], drums: Drums::Taiko, lead: Lead::Saw, pad: true },
    Theme { bpm: 172.0, scale: PHRYGIAN, root: 35, prog: [0, 0, 1, 1, 8, 8, 7, 1], drums: Drums::Breaks, lead: Lead::Square, pad: true },
    Theme { bpm: 148.0, scale: DOUBLE_HARM, root: 37, prog: [0, 5, 8, 5, 0, 5, 11, 7], drums: Drums::March, lead: Lead::Flute, pad: true },
    Theme { bpm: 180.0, scale: MINOR, root: 40, prog: [0, 0, 10, 10, 8, 8, 7, 3], drums: Drums::Rock, lead: Lead::Saw, pad: true },
];
