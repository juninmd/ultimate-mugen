use crate::gfx::*;
use crate::i18n::tr3;
use super::shapes::sunburst;
use crate::poly;
use crate::ui::hex;
use ume_engine::awakening::AwakeningLook;
use ume_engine::chardef::FormInfo;
use ume_engine::fighter::Fighter;
use ume_engine::form_wheel::{Choice, Reach, WheelOption};

const FALLBACKS: [&str; 4] = ["#ffc53d", "#ff5a3c", "#58b7ff", "#c77dff"];

fn form_info(f: &Fighter, choice: Choice) -> Option<&FormInfo> {
    match choice {
        Choice::Form(form) => f.base_def.forms.get((form as usize).checked_sub(1)?),
        _ => None,
    }
}

fn look_of(f: &Fighter, choice: Choice) -> Option<AwakeningLook> {
    match choice {
        Choice::Form(0) | Choice::Potential | Choice::Fury => None,
        Choice::Form(_) => form_info(f, choice).and_then(|info| info.look).or(f.base_def.awakening),
    }
}

pub(super) fn color_of(f: &Fighter, choice: Choice) -> Color {
    let own = look_of(f, choice).map(|look| Color::from_rgba(look.color[0], look.color[1], look.color[2], 255));
    own.unwrap_or_else(|| match choice {
        Choice::Form(0) => hex("#9aa6d6"),
        Choice::Form(form) => hex(FALLBACKS[(form as usize - 1) % FALLBACKS.len()]),
        Choice::Potential => hex("#35e0c0"),
        Choice::Fury => hex("#ff3d2e"),
    })
}

pub(super) fn emblem(f: &Fighter, choice: Choice, center: Vec2, size: [f32; 2], clock: f32) {
    match (look_of(f, choice).filter(|look| look.emblem.is_some()), choice) {
        (_, Choice::Form(0)) => {}
        (Some(look), Choice::Form(form)) => crate::vfx::draw_emblem(center, size, &look, form, clock, 0.5),
        _ => sunburst(center, [size[0] * 0.6, size[1]], clock * 0.25, poly::with_a(color_of(f, choice), 0.55)),
    }
}

pub(super) fn name_of(f: &Fighter, choice: Choice) -> String {
    match choice {
        Choice::Form(0) => tr3("Base", "Base", "Base").into(),
        Choice::Form(_) => match form_info(f, choice) {
            Some(info) if !info.name.is_empty() => crate::i18n::fighter_lines::shown(&info.name).into(),
            _ => tr3("Despertar", "Awakening", "Despertar").into(),
        },
        Choice::Potential => tr3("Potencial", "Potential", "Potencial").into(),
        Choice::Fury => tr3("Fúria", "Fury", "Furia").into(),
    }
}

pub(super) fn tag_of(f: &Fighter, option: &WheelOption) -> String {
    match option.reach {
        Reach::Current => tr3("FORMA ATUAL", "CURRENT FORM", "FORMA ACTUAL").into(),
        Reach::Ready if option.cost <= 0.0 => tr3("GRÁTIS", "FREE", "GRATIS").into(),
        Reach::Ready => format!("{:.0} KI", option.cost),
        Reach::Missing(lack) => format!("{} {:.0} KI", tr3("FALTAM", "NEEDS", "FALTAN"), lack.ceil()),
        Reach::Locked if spent(f, option.choice) => tr3("JÁ USADO", "ALREADY USED", "YA USADO").into(),
        Reach::Locked => tr3("BLOQUEADO", "LOCKED", "BLOQUEADO").into(),
    }
}

fn spent(f: &Fighter, choice: Choice) -> bool {
    match choice {
        Choice::Potential => f.potential.potential_used,
        Choice::Fury => f.potential.fury_used,
        Choice::Form(_) => false,
    }
}

fn percent(factor: f32) -> i32 {
    ((factor - 1.0) * 100.0).round() as i32
}

pub(super) fn bonus_of(f: &Fighter, choice: Choice) -> String {
    let Some(info) = form_info(f, choice) else { return String::new() };
    [(percent(info.attack), tr3("ATAQUE", "ATTACK", "ATAQUE")), (percent(info.defense), tr3("DEFESA", "DEFENSE", "DEFENSA"))]
        .iter()
        .filter(|(gain, _)| *gain != 0)
        .map(|(gain, stat)| format!("{gain:+}% {stat}"))
        .collect::<Vec<_>>()
        .join(" · ")
}
