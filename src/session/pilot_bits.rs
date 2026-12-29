use super::{dummy_tape, intro_skip, replay_cursor, ring_input, shortcut, Pilot, Session};
use crate::controls::Controls;
use ume_engine::chardef::Source;
use ume_engine::input::{k, InputSource};

pub(super) fn write_slot(bits: &mut [u32], target: usize, b: u32, human: bool) -> bool {
    if !human && bits[target] & k::PILOT != 0 {
        return false;
    }
    bits[target] = if human { b | k::PILOT } else { b };
    true
}

pub(super) fn collect(
    s: &mut Session,
    c: &mut Controls,
    roots: &[usize],
) -> (Vec<u32>, Option<u32>) {
    let mut bits = vec![0u32; roots.len()];
    let tag = s.m.team_tag;
    let mut human_bits = None;
    for slot in 0..s.pilots.len() {
        let Some(fi) = s.pilot_fighter(slot, roots) else {
            continue;
        };
        if tag && slot < 2 && s.tag_last[slot] != Some(fi) {
            s.tag_last[slot] = Some(fi);
            if let Pilot::Cpu(ai) = &mut s.pilots[slot] {
                ai.reset();
            }
        }
        let p = &mut s.pilots[slot];
        let replay_bits = if let Pilot::Replay(v, i) = &mut *p {
            Some(replay_cursor::next(v, i))
        } else {
            None
        };
        if !s.m.fighters[fi].alive {
            if let Pilot::Human(h) = p {
                c.touch.macro_q[(*h).min(1)].clear();
            }
            continue;
        }
        let mut b = match &mut *p {
            Pilot::Cpu(ai) => ai.poll(&s.m, fi),
            Pilot::Dummy(plan) => plan.bits(&s.m, fi, &s.learner),
            Pilot::Replay(..) => replay_bits.unwrap_or(0),
            Pilot::Human(h) => {
                let raw = ring_input::read(&s.m, &mut s.r.ring, c, (*h, fi), s.duo);
                let f = &s.m.fighters[fi];
                let raw = c.map_simple(*h, raw, f.facing);
                let mut b = shortcut::take_slots(
                    c,
                    (*h).min(1),
                    raw,
                    &f.def.display_name,
                    &f.def.commands,
                    f.facing,
                );
                b |= intro_skip::bits(&s.m, c, s.auto_skip_intro);
                if tag && b & k::T != 0 {
                    b = (b & !k::T) | k::TAG;
                }
                if s.m.fighters[fi].def.source == Source::Mugen
                    && b & (k::D2 | k::W | k::E) != 0
                    && c.touch.macro_q[(*h).min(1)].is_empty()
                {
                    let which = if b & k::D2 != 0 && b & k::W != 0 {
                        4
                    } else if b & k::D2 != 0 {
                        1
                    } else if b & k::W != 0 {
                        2
                    } else {
                        3
                    };
                    c.touch.macro_q[(*h).min(1)]
                        .extend(shortcut::mugen_macro(s.m.fighters[fi].facing, which));
                    b &= !(k::D2 | k::W | k::E);
                }
                b
            }
        };
        if tag && matches!(p, Pilot::Cpu(_)) && Session::cpu_wants_tag(&s.m, fi) {
            b |= k::TAG;
        }
        let Some(target) = roots.iter().position(|&r| r == fi) else {
            continue;
        };
        let human = matches!(s.pilots[slot], Pilot::Human(_));
        if !write_slot(&mut bits, target, b, human) {
            continue;
        }
        if matches!(s.pilots[slot], Pilot::Human(0)) {
            s.learner.observe(b, s.m.fighters[fi].facing);
            human_bits = Some(dummy_tape::record(b, s.m.fighters[fi].facing));
        }
    }
    (bits, human_bits)
}
