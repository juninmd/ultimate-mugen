use super::Match;

pub(super) const MAX_HITS_PER_TICK: usize = 32;

pub(super) fn keep(
    m: &Match,
    pending: &[(usize, usize, (f32, f32))],
    count: usize,
) -> [bool; MAX_HITS_PER_TICK] {
    let mut keep = [true; MAX_HITS_PER_TICK];
    let mut dodge = [false; MAX_HITS_PER_TICK];
    for i in 0..count {
        if let Some(hd) = m.fighters[pending[i].0].hitdef.as_ref() {
            dodge[i] = hd.priority_type == 2;
        }
    }
    if m.holds_court() {
        return keep;
    }
    for i in 0..count {
        for j in i + 1..count {
            let (ai, di, _) = pending[i];
            let (aj, dj, _) = pending[j];
            if ai != dj || aj != di {
                continue;
            }
            let ci = m.fighters[ai]
                .hitdef
                .as_ref()
                .map_or(0, |h| h.priority_type);
            let cj = m.fighters[aj]
                .hitdef
                .as_ref()
                .map_or(0, |h| h.priority_type);
            if dodge[i] || dodge[j] || (ci == 1 && cj == 1) {
                keep[i] = false;
                keep[j] = false;
            } else if ci == 1 {
                keep[i] = false;
            } else if cj == 1 {
                keep[j] = false;
            } else {
                let pi = m.fighters[ai].hitdef.as_ref().map_or(0, |h| h.priority);
                let pj = m.fighters[aj].hitdef.as_ref().map_or(0, |h| h.priority);
                match pi.cmp(&pj) {
                    std::cmp::Ordering::Greater => keep[j] = false,
                    std::cmp::Ordering::Less => keep[i] = false,
                    std::cmp::Ordering::Equal => {}
                }
            }
        }
    }
    keep
}
