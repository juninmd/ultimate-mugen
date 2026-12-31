use super::ability_spec::FormSpec;
use super::types::{NativeChar, NativeMove};
use serde_json::Value;
use ume_engine::chardef::FormInfo;

pub(super) fn build_forms(
    nc: &NativeChar,
    pal_no: i32,
    with_images: bool,
    only: Option<&[i32]>,
) -> Vec<FormInfo> {
    let mut forms = vec![];
    if let Some(spec) = &nc.abilities {
        for f in &spec.forms {
            let target = f
                .character
                .as_deref()
                .filter(|_| only.is_none())
                .and_then(|id| super::linked::body(id, pal_no, with_images));
            forms.push(FormInfo {
                name: f.name.clone(),
                cost: f.cost.unwrap_or(1000.0).max(0.0),
                attack: f.attack.unwrap_or(1.3),
                defense: f.defense.unwrap_or(1.25),
                target,
                target_form: f.character_form,
                look: f
                    .awakening
                    .as_ref()
                    .and_then(|spec| super::awakening::form_look(nc, spec)),
            });
        }
    }
    if forms.is_empty() {
        if let Some(name) = &nc.form {
            forms.push(FormInfo {
                name: name.clone(),
                cost: 1000.0,
                attack: 1.3,
                defense: 1.25,
                target: None,
                target_form: 0,
                look: None,
            });
        }
    }
    forms
}

pub fn form_palette(form: &FormSpec, palette: Option<&Value>) -> Option<Value> {
    let pal = form.palette.as_ref()?;
    let mut colors = palette
        .and_then(|p| p.get("colors").unwrap_or(p).as_object())
        .cloned()
        .unwrap_or_default();
    if let Some(parts) = &form.parts {
        if let Some(overrides) = pal.get("colors").unwrap_or(pal).as_object() {
            for (k, v) in overrides {
                if parts.iter().any(|p| p == k) {
                    colors.insert(k.clone(), v.clone());
                }
            }
        }
    } else if let Some(overrides) = pal.get("colors").unwrap_or(pal).as_object() {
        colors.extend(overrides.clone());
    }
    colors.insert("_awakening".into(), Value::Bool(true));
    Some(Value::Object(colors))
}

pub(super) fn collect_form_moves<'a>(
    nc: &'a NativeChar,
) -> Vec<(&'a NativeMove, Option<String>, u32)> {
    let mut out = vec![];
    let Some(spec) = &nc.abilities else {
        for m in &nc.moves {
            out.push((m, None, u32::MAX));
        }
        return out;
    };
    let replacing: Vec<u32> = spec
        .forms
        .iter()
        .enumerate()
        .filter(|(_, f)| f.replace_moves)
        .map(|(i, _)| (i + 1) as u32)
        .collect();
    let base_cond = (!replacing.is_empty()).then(|| {
        replacing
            .iter()
            .map(|n| format!("form != {n}"))
            .collect::<Vec<_>>()
            .join(" && ")
    });
    let base_mask = replacing.iter().fold(u32::MAX, |mask, n| mask & !(1 << n));
    for m in &nc.moves {
        if m.kind == "normal" {
            out.push((m, None, u32::MAX));
        } else {
            out.push((m, base_cond.clone(), base_mask));
        }
    }
    for (i, form) in spec.forms.iter().enumerate() {
        let form_no = (i + 1) as u32;
        let cond = if form.replace_moves {
            Some(format!("form = {form_no}"))
        } else {
            Some(format!("form >= {form_no}"))
        };
        let mask = if form.replace_moves {
            1 << form_no
        } else {
            u32::MAX << form_no
        };
        for m in &form.moves {
            out.push((m, cond.clone(), mask));
        }
    }
    out
}
