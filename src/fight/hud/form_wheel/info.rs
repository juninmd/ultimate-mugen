use super::shapes::sunburst;
use crate::gfx::*;
use crate::i18n::tr3;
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
        Choice::Form(_) => form_info(f, choice)
            .and_then(|info| info.look)
            .or(f.base_def.awakening),
    }
}

pub(super) fn color_of(f: &Fighter, choice: Choice) -> Color {
    let own = look_of(f, choice)
        .map(|look| Color::from_rgba(look.color[0], look.color[1], look.color[2], 255));
    own.unwrap_or_else(|| match choice {
        Choice::Form(0) => hex("#9aa6d6"),
        Choice::Form(form) => hex(FALLBACKS[(form as usize - 1) % FALLBACKS.len()]),
        Choice::Potential => hex("#35e0c0"),
        Choice::Fury => hex("#ff3d2e"),
    })
}

pub(super) fn emblem(f: &Fighter, choice: Choice, center: Vec2, size: [f32; 2], clock: f32) {
    match (
        look_of(f, choice).filter(|look| look.emblem.is_some()),
        choice,
    ) {
        (_, Choice::Form(0)) => {}
        (Some(look), Choice::Form(form)) => {
            crate::vfx::draw_emblem(center, size, &look, form, clock, 0.5)
        }
        _ => sunburst(
            center,
            [size[0] * 0.6, size[1]],
            clock * 0.25,
            poly::with_a(color_of(f, choice), 0.55),
        ),
    }
}

pub(super) fn name_of(f: &Fighter, choice: Choice) -> String {
    match choice {
        Choice::Form(0) => tr3("Base", "Base", "Base").into(),
        Choice::Form(_) => match form_info(f, choice) {
            Some(info) if !info.name.is_empty() => {
                crate::i18n::fighter_lines::shown(&info.name).into()
            }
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
        Reach::Missing(lack) => {
            format!("{} {:.0} KI", tr3("FALTAM", "NEEDS", "FALTAN"), lack.ceil())
        }
        Reach::Locked if spent(f, option.choice) => {
            tr3("JÁ USADO", "ALREADY USED", "YA USADO").into()
        }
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

fn attack_gain(base: f64, info: &FormInfo) -> i32 {
    let body = info
        .target
        .as_ref()
        .map_or(1.0, |body| body.force() / base.max(1.0));
    percent(info.attack * body as f32)
}

fn climbed(forms: &[FormInfo], info: &FormInfo) -> FormInfo {
    let mut total = info.clone();
    if info.target.is_none() {
        let below = forms
            .iter()
            .take_while(|form| !std::ptr::eq(*form, info))
            .filter(|form| form.target.is_none());
        (total.attack, total.defense) = below
            .fold((info.attack, info.defense), |(attack, defense), form| {
                (attack * form.attack, defense * form.defense)
            });
    }
    total
}

pub(super) fn bonus_of(f: &Fighter, choice: Choice) -> String {
    let Some(info) = form_info(f, choice).map(|info| climbed(&f.base_def.forms, info)) else {
        return String::new();
    };
    [
        (
            attack_gain(f.base_def.force(), &info),
            tr3("ATAQUE", "ATTACK", "ATAQUE"),
        ),
        (percent(info.defense), tr3("DEFESA", "DEFENSE", "DEFENSA")),
    ]
    .iter()
    .filter(|(gain, _)| *gain != 0)
    .map(|(gain, stat)| format!("{gain:+}% {stat}"))
    .collect::<Vec<_>>()
    .join(" · ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use ume_engine::chardef::{CharDef, FORCE};

    #[test]
    fn a_linked_form_shows_how_much_stronger_its_body_is() {
        let mut body = CharDef::empty("body");
        body.constants.insert("data.attack".into(), 90.0);
        body.constants.insert(FORCE.into(), 180.0);
        let mut info = FormInfo {
            name: String::new(),
            cost: 0.0,
            attack: 1.0,
            defense: 1.0,
            target: Some(body.into()),
            target_form: 0,
            look: None,
        };
        assert_eq!(attack_gain(120.0, &info), 50);
        info.target = None;
        info.attack = 1.25;
        assert_eq!(attack_gain(120.0, &info), 25);
    }

    #[test]
    fn an_own_form_shows_everything_gained_since_the_base() {
        let form = |attack, defense, target| FormInfo {
            name: String::new(),
            cost: 0.0,
            attack,
            defense,
            target,
            target_form: 0,
            look: None,
        };
        let forms = [
            form(1.3, 1.2, None),
            form(1.312, 1.3, None),
            form(1.1, 1.05, Some(CharDef::empty("body").into())),
        ];
        let gains = |i: usize| {
            let total = climbed(&forms, &forms[i]);
            (percent(total.attack), percent(total.defense))
        };
        assert_eq!(
            [gains(0), gains(1), gains(2)],
            [(30, 20), (71, 56), (10, 5)]
        );
    }
}
