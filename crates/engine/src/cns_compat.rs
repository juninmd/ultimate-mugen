use crate::chardef::{next_uid, safe_expr, Controller, Param, StateDef};

fn param<'a>(c: &'a Controller, key: &str) -> Option<&'a str> {
    c.params
        .iter()
        .find(|(name, _)| name == key)
        .map(|(_, value)| value.raw.as_str())
}

fn set_param(c: &mut Controller, key: &str, raw: &str) {
    if let Some((_, value)) = c.params.iter_mut().find(|(name, _)| name == key) {
        *value = Param::new(raw);
    } else {
        c.params.push((key.to_string(), Param::new(raw)));
    }
}

fn set_trigger(c: &mut Controller, raw: &str) {
    c.trigger_all.clear();
    c.triggers.clear();
    c.triggers.push(vec![safe_expr(raw)]);
}

fn make_controller(
    kind: &str,
    label: String,
    triggers: Vec<&str>,
    params: &[(&str, &str)],
) -> Controller {
    Controller {
        kind: kind.to_string(),
        label,
        trigger_all: vec![],
        triggers: triggers
            .into_iter()
            .map(|trigger| vec![safe_expr(trigger)])
            .collect(),
        params: params
            .iter()
            .map(|(key, value)| (key.to_string(), Param::new(value)))
            .collect(),
        persistent: 1,
        ignore_hitpause: false,
        uid: next_uid(),
    }
}

fn upgrade_aimed_teleport(sd: &mut StateDef) {
    for c in &mut sd.controllers {
        if c.kind != "varset" {
            continue;
        }
        let Some(value) = param(c, "fvar(33)") else {
            continue;
        };
        if !value.contains("FrontEdgeDist") && !value.contains("StageFrontEdgeDist") {
            continue;
        }
        set_param(
            c,
            "fvar(33)",
            "Max(Min(fvar(33), Max(StageFrontEdgeDist - ScreenWidth / 2 - 16, 0)), -Max(StageBackEdgeDist - ScreenWidth / 2 - 16, 0))",
        );
    }
    let aimed = sd
        .controllers
        .iter()
        .any(|c| c.kind == "varset" && param(c, "fvar(33)").is_some());
    if !aimed {
        return;
    }
    for c in &mut sd.controllers {
        if c.kind != "zoom" {
            continue;
        }
        let Some(scale) = param(c, "scale") else {
            continue;
        };
        if !scale.contains("fvar(33)") {
            continue;
        }
        set_param(c, "fit", "1");
        set_param(c, "scale", "1");
        set_param(c, "pos", "Facing * fvar(33), fvar(34)");
        set_trigger(c, "1");
    }
}

fn upgrade_genki_sphere(sd: &mut StateDef) {
    for c in &mut sd.controllers {
        if c.kind == "angledraw" {
            if let Some(scale) = param(c, "scale") {
                if scale.contains("Sin(")
                    && (scale.contains("fvar(0)") || scale.contains("fvar(9)"))
                {
                    let variable = if scale.contains("fvar(0)") {
                        "fvar(0)"
                    } else {
                        "fvar(9)"
                    };
                    let clean = format!("{variable} / 540, {variable} / 540");
                    set_param(c, "scale", &clean);
                }
            }
        }
    }
}

fn upgrade_genki_flight(sd: &mut StateDef) {
    let full_size = sd.controllers.iter().any(|c| {
        c.kind == "varset"
            && param(c, "fvar(9)").is_some_and(|value| value.trim().replace(' ', "") == "fvar(0)")
    });
    if !full_size {
        return;
    }
    sd.controllers.retain(|c| {
        let condenses = c.kind == "varset"
            && param(c, "fvar(9)").is_some_and(|value| value.contains("Max(fvar(9)"));
        let lifts = c.kind == "posadd"
            && param(c, "y").is_some_and(|value| value.contains("fvar(9) - Max(fvar(9)"));
        !condenses && !lifts
    });
    for c in &mut sd.controllers {
        if c.kind == "changestate" && c.raw("value").is_some_and(|value| value.trim() == "3121") {
            c.trigger_all.clear();
            c.triggers = vec![
                vec![safe_expr("var(1) >= 40")],
                vec![safe_expr("Time > 420")],
            ];
        }
        if c.kind == "velset" && param(c, "x").is_some_and(|value| value.contains("fvar(7)")) {
            set_trigger(c, "(NearestFoe,Alive || Time = 0)");
        }
        if c.kind == "hitdef"
            && c.raw("damage")
                .is_some_and(|value| value.contains("fvar(8)"))
        {
            set_trigger(c, "Time % 4 = 0 && Abs(NearestFoe,Pos X - Pos X) < 160");
        }
    }
    if !sd
        .controllers
        .iter()
        .any(|c| c.label == "Genki Dama Falls When The Hunt Misses")
    {
        sd.controllers.push(make_controller(
            "velset",
            "Genki Dama Falls When The Hunt Misses".into(),
            vec![
                "Time > 0 && !(NearestFoe,Alive)",
                "Time > 180 && var(1) = 0",
            ],
            &[("x", "4"), ("y", "20")],
        ));
    }
    if !sd
        .controllers
        .iter()
        .any(|c| c.label == "Genki Dama Meets The Ground")
    {
        sd.controllers.push(make_controller(
            "posset",
            "Genki Dama Meets The Ground".into(),
            vec!["WorldPos Y >= 0 || WorldPos Y + Vel Y >= 0"],
            &[("y", "0")],
        ));
    }
    let has_ground_burst = sd
        .controllers
        .iter()
        .any(|c| c.label.ends_with("Genki Dama Ground Explosion"));
    if !has_ground_burst {
        if let Some(sid) = sd.controllers.iter().find_map(|c| {
            if c.kind == "changestate" && c.raw("value").is_some_and(|value| value.trim() == "3121")
            {
                c.label
                    .strip_prefix("State ")
                    .and_then(|rest| rest.split(',').next())
                    .and_then(|id| id.trim().parse::<i32>().ok())
            } else {
                None
            }
        }) {
            sd.controllers.push(make_controller(
                "changestate",
                format!("State {sid}, Genki Dama Ground Explosion"),
                vec!["WorldPos Y >= 0 || WorldPos Y + Vel Y >= 0"],
                &[("value", "3121")],
            ));
        }
    }
}

pub(crate) fn upgrade_state(sd: &mut StateDef) {
    upgrade_aimed_teleport(sd);
    upgrade_genki_sphere(sd);
    upgrade_genki_flight(sd);
}
