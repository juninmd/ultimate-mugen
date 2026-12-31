use crate::gfx::*;
use crate::poly;
use crate::ui::{Align, Ui};
use ume_engine::chardef::MoveInfo;
use ume_engine::fighter::Fighter;
use ume_engine::matchs::{Match, BASE_H, BASE_W};

const MIN_COST: f32 = 500.0;
const SHOW_TICKS: i32 = 72;
const FADE_IN: f32 = 5.0;
const FADE_OUT: f32 = 12.0;
const BOX_W: f32 = 286.0;
const BOX_H: f32 = 38.0;
const CALL_BOTTOM: f32 = 0.72;
const NAME_SIZE: f32 = 6.6;
const MOVE_SIZE: f32 = 11.5;
const TAG_SIZE: f32 = 5.4;
const MAX_NAME: usize = 22;
const MAX_MOVE: usize = 30;

fn is_important(mv: &MoveInfo) -> bool {
    mv.cost >= MIN_COST || mv.drain
}

fn active<'a>(m: &'a Match, human: &[u32]) -> Option<(&'a Fighter, &'a MoveInfo)> {
    let mut best: Option<(&Fighter, &MoveInfo)> = None;
    for f in m
        .fighters
        .iter()
        .filter(|f| !f.is_helper && !f.destroyed && f.alive)
    {
        if f.state_no < 1000 || !(0..=SHOW_TICKS).contains(&f.state_time) {
            continue;
        }
        let Some(mv) = f
            .def
            .movelist
            .iter()
            .find(|mv| mv.state == f.state_no && is_important(mv))
        else {
            continue;
        };
        let mine = human.contains(&f.id);
        let better = match best {
            None => true,
            Some((b, bmv)) => {
                let b_mine = human.contains(&b.id);
                mine > b_mine
                    || (mine == b_mine
                        && (f.state_time < b.state_time
                            || (f.state_time == b.state_time && mv.cost > bmv.cost)))
            }
        };
        if better {
            best = Some((f, mv));
        }
    }
    best
}

fn short(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let mut cut: String = text.chars().take(max.saturating_sub(3)).collect();
    cut.push_str("...");
    cut
}

fn tier(mv: &MoveInfo) -> &'static str {
    if mv.drain {
        crate::i18n::tr3("DRENAGEM", "DRAIN", "DRENAJE")
    } else if mv.cost >= 3000.0 {
        crate::i18n::tr3("ULTIMATE", "ULTIMATE", "ULTIMATE")
    } else {
        crate::i18n::tr3("SUPER", "SUPER", "SUPER")
    }
}

fn fit_size(ui: &Ui, text: &str, size: f32, max_px: f32, s: f32) -> f32 {
    let w = measure_text(text, Some(&ui.display), (size * s).max(9.0) as u16, 1.0).width;
    if w <= max_px || w <= 0.0 {
        size
    } else {
        (size * max_px / w).max(size * 0.6)
    }
}

pub(super) fn draw<P, O>(
    ui: &Ui,
    p: &P,
    outlined: &O,
    s: f32,
    gt: f32,
    m: &Match,
    human: &[u32],
    comic: bool,
) where
    P: Fn(f32, f32) -> Vec2,
    O: Fn(&str, f32, f32, f32, Color, Align),
{
    if !crate::tweaks::current().move_callouts {
        return;
    }
    let Some((f, mv)) = active(m, human) else {
        return;
    };
    let t = f.state_time as f32;
    let total = SHOW_TICKS as f32;
    let fade_in = (0.65 + t / FADE_IN).clamp(0.0, 1.0);
    let a = fade_in * ((total - t) / FADE_OUT).clamp(0.0, 1.0);
    if a <= 0.0 {
        return;
    }
    let slide = (1.0 - fade_in).powi(2) * 9.0;
    let cx = BASE_W / 2.0;
    let cy = BASE_H * CALL_BOTTOM + slide;
    if comic {
        let at = ui.to_virtual(p(cx, cy));
        return super::comic::callout(
            ui,
            &super::comic::Call {
                fighter: f,
                name: &mv.name,
                tier: tier(mv),
                at: (at.x, at.y),
                shown: a,
            },
            t,
        );
    }
    let (half_w, half_h) = (BOX_W / 2.0, BOX_H / 2.0);
    let accent = super::palette::side_color(f.side.min(1));
    let lean = 7.0;
    let plate = [
        p(cx - half_w, cy - half_h),
        p(cx + half_w - lean, cy - half_h),
        p(cx + half_w, cy + half_h),
        p(cx - half_w + lean, cy + half_h),
    ];
    poly::solid(&plate, Color::new(0.025, 0.018, 0.075, 0.82 * a));
    let stripe = [
        p(cx - half_w, cy - half_h),
        p(cx - half_w + 3.5, cy - half_h),
        p(cx - half_w + 3.5 + lean, cy + half_h),
        p(cx - half_w + lean, cy + half_h),
    ];
    poly::solid(&stripe, poly::with_a(accent, 0.96 * a));
    let pulse = 0.75 + 0.25 * (gt * 9.0).sin().abs();
    for y in [-half_h, half_h] {
        let edge = [
            p(cx - half_w + 6.0, cy + y),
            p(cx + half_w - lean, cy + y),
            p(cx + half_w - lean + 1.2, cy + y + 0.6),
            p(cx - half_w + 5.4, cy + y + 0.6),
        ];
        poly::solid(&edge, poly::with_a(accent, 0.55 * pulse * a));
    }
    let max_w = (BOX_W - 34.0) * s;
    let name = short(
        crate::i18n::fighter_lines::shown(&f.def.display_name),
        MAX_NAME,
    );
    let move_name = short(crate::i18n::fighter_lines::shown(&mv.name), MAX_MOVE);
    let tag = tier(mv);
    let tag_size = fit_size(ui, tag, TAG_SIZE, max_w, s);
    let name_size = fit_size(ui, &name, NAME_SIZE, max_w, s);
    let move_size = fit_size(ui, &move_name, MOVE_SIZE, max_w, s);
    outlined(
        tag,
        cx + 1.5,
        cy - 8.0,
        tag_size,
        poly::with_a(accent, 0.95 * a),
        Align::Center,
    );
    outlined(
        &name,
        cx + 1.5,
        cy + 1.0,
        name_size,
        Color::new(1.0, 0.95, 0.98, 0.92 * a),
        Align::Center,
    );
    outlined(
        &move_name,
        cx + 1.5,
        cy + 13.0,
        move_size,
        Color::new(1.0, 1.0, 1.0, a),
        Align::Center,
    );
    let sheen_x = cx - half_w + ((gt * 70.0) % (BOX_W + 40.0));
    if sheen_x > cx - half_w && sheen_x < cx + half_w - lean {
        let sheen = [
            p(sheen_x, cy - half_h + 1.0),
            p(sheen_x + 1.2, cy - half_h + 1.0),
            p(sheen_x + 1.2 + lean, cy + half_h - 1.0),
            p(sheen_x + lean, cy + half_h - 1.0),
        ];
        poly::solid(&sheen, Color::new(1.0, 1.0, 1.0, 0.10 * a));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use ume_engine::chardef::CharDef;
    use ume_engine::common::{common_def, flat_stage};

    fn mv(name: &str, cost: f32, state: i32, drain: bool) -> MoveInfo {
        MoveInfo {
            name: name.into(),
            input: String::new(),
            command: name.into(),
            cost,
            drain,
            forms: u32::MAX,
            state,
            description: String::new(),
        }
    }

    fn arena(def: Arc<CharDef>) -> Match {
        let mut m = Match::new(common_def(), None, flat_stage());
        m.add_player(def.clone(), 0, 0, 1);
        m.add_player(def, 1, 0, 2);
        m
    }

    #[test]
    fn only_charged_or_draining_moves_qualify() {
        assert!(!is_important(&mv("Jab", 0.0, 1000, false)));
        assert!(!is_important(&mv("Cheap", 250.0, 1001, false)));
        assert!(is_important(&mv("Nova Cannon", 1000.0, 3000, false)));
        assert!(is_important(&mv("Supernova", 3000.0, 3001, false)));
        assert!(is_important(&mv("Burn", 0.0, 3002, true)));
    }

    #[test]
    fn the_active_callout_follows_the_newest_important_move() {
        let mut def = CharDef::empty("akio");
        def.display_name = "Akio".into();
        def.movelist.push(mv("Jab", 0.0, 1000, false));
        def.movelist.push(mv("Nova Cannon", 1000.0, 3000, false));
        def.movelist
            .push(mv("Supernova Barrage", 3000.0, 3001, false));
        let mut m = arena(Arc::new(def));
        m.fighters[0].state_no = 1000;
        m.fighters[0].state_time = 4;
        assert!(active(&m, &[]).is_none(), "normals stay quiet");
        m.fighters[0].state_no = 3000;
        m.fighters[0].state_time = 4;
        assert_eq!(
            active(&m, &[]).map(|(_, mv)| mv.name.as_str()),
            Some("Nova Cannon")
        );
        m.fighters[1].state_no = 3001;
        m.fighters[1].state_time = 2;
        assert_eq!(
            active(&m, &[]).map(|(_, mv)| mv.name.as_str()),
            Some("Supernova Barrage")
        );
        m.fighters[1].state_no = 0;
        m.fighters[0].state_time = SHOW_TICKS + 1;
        assert!(
            active(&m, &[]).is_none(),
            "the callout fades out with the move"
        );
    }

    #[test]
    fn higher_cost_wins_when_two_moves_start_on_the_same_tick() {
        let mut def = CharDef::empty("akio");
        def.movelist.push(mv("Nova Cannon", 1000.0, 3000, false));
        def.movelist
            .push(mv("Supernova Barrage", 3000.0, 3001, false));
        let mut m = arena(Arc::new(def));
        m.fighters[0].state_no = 3000;
        m.fighters[0].state_time = 3;
        m.fighters[1].state_no = 3001;
        m.fighters[1].state_time = 3;
        assert_eq!(
            active(&m, &[]).map(|(_, mv)| mv.name.as_str()),
            Some("Supernova Barrage")
        );
    }

    #[test]
    fn a_human_power_keeps_its_callout_over_a_cpu_super() {
        let mut def = CharDef::empty("akio");
        def.movelist.push(mv("Nova Cannon", 1000.0, 3000, false));
        def.movelist
            .push(mv("Supernova Barrage", 3000.0, 3001, false));
        let mut m = arena(Arc::new(def));
        m.fighters[0].state_no = 3000;
        m.fighters[0].state_time = 4;
        m.fighters[1].state_no = 3001;
        m.fighters[1].state_time = 1;
        let human = [m.fighters[0].id];
        assert_eq!(
            active(&m, &human).map(|(_, mv)| mv.name.as_str()),
            Some("Nova Cannon")
        );
        assert_eq!(
            active(&m, &[]).map(|(_, mv)| mv.name.as_str()),
            Some("Supernova Barrage")
        );
    }

    #[test]
    fn long_names_are_shortened_for_the_banner() {
        assert_eq!(short("Nova Cannon", MAX_MOVE), "Nova Cannon");
        let cut = short("Hundred Mirage Tempest Of The Ninth Heaven", MAX_MOVE);
        assert!(cut.chars().count() <= MAX_MOVE && cut.ends_with("..."));
    }
}
