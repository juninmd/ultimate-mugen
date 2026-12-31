use super::themes::{Drums, Lead, Theme};

const HARMONIC: &[i32] = &[0, 2, 3, 5, 7, 8, 11, 12];
const PHRYGIAN: &[i32] = &[0, 1, 3, 5, 7, 8, 12];
const MINOR: &[i32] = &[0, 2, 3, 5, 7, 8, 10, 12];
const DOUBLE_HARM: &[i32] = &[0, 1, 4, 5, 7, 8, 11, 12];
const DORIAN: &[i32] = &[0, 2, 3, 5, 7, 9, 10, 12];
const MIXO: &[i32] = &[0, 2, 4, 5, 7, 9, 10, 12];

pub const EPIC: [Theme; 12] = [
    Theme {
        bpm: 156.0,
        scale: HARMONIC,
        root: 36,
        prog: [0, 0, 8, 8, 5, 5, 7, 7],
        drums: Drums::March,
        lead: Lead::Saw,
        pad: true,
    },
    Theme {
        bpm: 164.0,
        scale: MINOR,
        root: 38,
        prog: [0, 8, 3, 10, 0, 8, 7, 10],
        drums: Drums::Taiko,
        lead: Lead::Saw,
        pad: true,
    },
    Theme {
        bpm: 172.0,
        scale: PHRYGIAN,
        root: 35,
        prog: [0, 0, 1, 1, 8, 8, 7, 1],
        drums: Drums::Breaks,
        lead: Lead::Square,
        pad: true,
    },
    Theme {
        bpm: 148.0,
        scale: DOUBLE_HARM,
        root: 37,
        prog: [0, 5, 8, 5, 0, 5, 11, 7],
        drums: Drums::March,
        lead: Lead::Flute,
        pad: true,
    },
    Theme {
        bpm: 180.0,
        scale: MINOR,
        root: 40,
        prog: [0, 0, 10, 10, 8, 8, 7, 3],
        drums: Drums::Rock,
        lead: Lead::Saw,
        pad: true,
    },
    Theme {
        bpm: 76.0,
        scale: DORIAN,
        root: 38,
        prog: [0, 0, 3, 5, 7, 7, 5, 3],
        drums: Drums::Breaks,
        lead: Lead::Pluck,
        pad: true,
    },
    Theme {
        bpm: 104.0,
        scale: MIXO,
        root: 43,
        prog: [0, 5, 7, 5, 0, 3, 7, 5],
        drums: Drums::Samba,
        lead: Lead::Flute,
        pad: true,
    },
    Theme {
        bpm: 88.0,
        scale: HARMONIC,
        root: 37,
        prog: [0, 3, 5, 3, 8, 5, 3, 0],
        drums: Drums::March,
        lead: Lead::Pluck,
        pad: true,
    },
    Theme {
        bpm: 110.0,
        scale: PHRYGIAN,
        root: 41,
        prog: [0, 0, 1, 5, 3, 1, 0, 5],
        drums: Drums::Rock,
        lead: Lead::Square,
        pad: true,
    },
    Theme {
        bpm: 122.0,
        scale: DOUBLE_HARM,
        root: 36,
        prog: [0, 1, 5, 1, 8, 5, 1, 0],
        drums: Drums::Taiko,
        lead: Lead::Saw,
        pad: true,
    },
    Theme {
        bpm: 132.0,
        scale: MINOR,
        root: 40,
        prog: [0, 8, 5, 7, 0, 10, 8, 7],
        drums: Drums::Breaks,
        lead: Lead::Saw,
        pad: true,
    },
    Theme {
        bpm: 126.0,
        scale: HARMONIC,
        root: 45,
        prog: [0, 0, 5, 5, 7, 7, 0, 7],
        drums: Drums::March,
        lead: Lead::Flute,
        pad: true,
    },
];
