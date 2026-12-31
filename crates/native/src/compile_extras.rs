use super::{CharDef, HitSpec, NativeChar, NativeMove, Value};

pub const AWAKENING_SOUND: (i32, i32) = (ume_engine::matchs::ENGINE_STATE_AWAKENING, 0);

pub(super) struct Lv {
    pub stop: i32,
    pub stun: i32,
    pub kb: f32,
    pub anim: &'static str,
}
pub(super) fn level(l: Option<&str>) -> Lv {
    match l.unwrap_or("medium") {
        "light" => Lv {
            stop: 9,
            stun: 12,
            kb: -3.5,
            anim: "Light",
        },
        "heavy" => Lv {
            stop: 13,
            stun: 20,
            kb: -6.0,
            anim: "Hard",
        },
        _ => Lv {
            stop: 11,
            stun: 16,
            kb: -4.5,
            anim: "Medium",
        },
    }
}
pub(super) fn guardflag(g: Option<&str>) -> &'static str {
    match g.unwrap_or("mid") {
        "high" => "HA",
        "low" => "L",
        "unblockable" => "",
        _ => "MA",
    }
}

pub(crate) fn hitdef_from_spec(h: &HitSpec, sm: f32, attr: &str, is_proj: bool) -> String {
    let damage = h.damage * sm;
    let gd = h
        .guard_damage
        .map(|g| g * sm)
        .unwrap_or((damage / 8.0).round());
    let lv = level(h.level.as_deref());
    let kb = h.knockback.unwrap_or([lv.kb, 0.0]);
    let launch = h.launch.unwrap_or(false);
    let air = h
        .air_knockback
        .unwrap_or([kb[0] * 0.8, if launch { -6.0 } else { -3.5 }]);
    let stop = h.hitstop.unwrap_or(lv.stop);
    let stun =
        h.hitstun.unwrap_or(lv.stun) + crate::element::extra_stun(h.element.as_deref(), h.stun);
    let spark = h.spark.unwrap_or(match h.level.as_deref() {
        Some("heavy") => 2,
        Some("light") => 0,
        _ => 1,
    });
    let prio = h.priority.unwrap_or(4);
    let hflag = h.hitflag.as_deref().unwrap_or("MAF");
    let (p1stop, p2stop) = h
        .pausetime
        .map(|p| (p[0], p[1]))
        .unwrap_or((if is_proj { 0 } else { stop }, stop));
    let (hs_g, hs_i) = h.hit_sound.map(|s| (s[0], s[1])).unwrap_or((5, spark));
    let (gs_g, gs_i) = h.guard_sound.map(|s| (s[0], s[1])).unwrap_or((6, 0));
    let (sp_x, sp_y) = h.spark_pos.map(|s| (s[0], s[1])).unwrap_or((0.0, 0.0));

    let mut s = format!(
        "attr = {attr}\ndamage = {damage}, {gd}\nanimtype = {}\nguardflag = {}\nhitflag = {hflag}\npriority = {prio}, Hit\npausetime = {p1stop}, {p2stop}\nguard.pausetime = {}, {}\nsparkno = {spark}\nguard.sparkno = 40\nsparkxy = {sp_x}, {sp_y}\nhitsound = {}{hs_g}, {hs_i}\nguardsound = {gs_g}, {gs_i}\nground.type = {}\nground.slidetime = {}\nground.hittime = {stun}\nground.velocity = {}, {}\nair.velocity = {}, {}\nair.hittime = {}\nguard.velocity = {}\nfall = {}\nair.fall = {}\nfall.recover = {}\ngetpower = {}, {}\ngivepower = {}, {}\n",
        lv.anim, guardflag(h.guard.as_deref()), if is_proj { 0 } else { stop - 2 }, stop - 2, if h.own_sound { "S" } else { "" },
        if h.guard.as_deref() == Some("low") { "Low" } else { "High" }, (stun as f32 * 0.6).round() as i32,
        kb[0], if launch { if kb[1] != 0.0 { kb[1] } else { -7.0 } } else { kb[1] }, air[0], air[1], stun + 6, kb[0] * 0.7,
        launch as i32, (launch || h.level.as_deref() == Some("heavy")) as i32, i32::from(h.recover.unwrap_or(true)),
        (damage * 1.2).round(), (damage * 0.5).round(), (damage * 0.6).round(), (damage * 0.3).round());
    if let Some(t) = h.shake {
        s += &format!("envshake.time = {t}\n");
    }
    s += &crate::element::hitdef_lines(h.element.as_deref(), h.stun, h.shake);
    if let Some(cp) = h.cornerpush {
        s += &format!("ground.cornerpush.veloff = {cp}\n");
    }
    if h.ground_bounce.unwrap_or(false) {
        s += "fall.damage = 15\nfall.envshake.time = 8\ndown.bounce = 1\n";
    }
    if h.wall_bounce.unwrap_or(false) {
        s += "fall.damage = 15\nfall.envshake.time = 8\nwall.bounce = 1\n";
    }
    s
}

pub(crate) fn hitdef_projectile(
    p: &super::ProjectileSpec,
    sm: f32,
    kb: Option<[f32; 2]>,
    attr: &str,
) -> String {
    let spec = HitSpec {
        at: 0,
        damage: p.damage * sm,
        guard_damage: p.guard_damage.map(|g| g * sm),
        level: Some(p.level.as_deref().unwrap_or("medium").into()),
        guard: None,
        knockback: kb,
        air_knockback: p.air_knockback,
        launch: Some(p.launch.unwrap_or(false)),
        hitstop: None,
        hitstun: None,
        spark: None,
        shake: p.shake,
        priority: Some(4),
        hitflag: p.hitflag.clone(),
        pausetime: p.pausetime,
        cornerpush: None,
        hit_sound: p.hit_sound,
        own_sound: p.own_sound,
        guard_sound: None,
        spark_pos: None,
        ground_bounce: None,
        wall_bounce: None,
        element: p.element.clone(),
        stun: p.stun,
        recover: p.recover,
    };
    hitdef_from_spec(&spec, 1.0, attr, true)
}

pub(crate) fn projectile_place(p: &super::ProjectileSpec) -> String {
    let postype = p
        .postype
        .as_ref()
        .map(|at| format!("postype = {at}\n"))
        .unwrap_or_default();
    postype
        + &p.scale
            .map(|scale| format!("projscale = {scale}, {scale}\n"))
            .unwrap_or_default()
}

pub(crate) fn passives_cns(nc: &NativeChar) -> String {
    let mut out = String::from("[Statedef -2]\n\n");
    if let Some(pass) = &nc.passives {
        if let Some(mr) = pass.meter_regen {
            if mr > 0.0 {
                out += &format!("[State -2, meter_regen]\ntype = PowerAdd\ntrigger1 = alive && roundstate = 2\nvalue = {mr}\n\n");
            }
        }
        if let Some(lr) = pass.life_regen {
            if lr != 0.0 {
                out += &format!("[State -2, life_regen]\ntype = LifeAdd\ntrigger1 = alive && roundstate = 2 && life < lifemax\nvalue = {lr}\n\n");
            }
        }
    }
    out
}

pub(crate) fn voice_state(m: &NativeMove, sid: i32) -> String {
    let Some((group, index)) = m.voice.as_deref().and_then(|voice| {
        let (group, index) = voice.split_once(',')?;
        Some((
            group.trim().parse::<u16>().ok()?,
            index.trim().parse::<u16>().ok()?,
        ))
    }) else {
        return move_sounds(m, sid);
    };
    format!("[State {sid}, voice]\ntype = PlaySnd\ntrigger1 = Time = 0\nvalue = {group}, {index}\nchannel = 4\nstopongethit = 1\n\n") + &move_sounds(m, sid)
}

fn move_sounds(m: &NativeMove, sid: i32) -> String {
    m.sounds.iter().map(|s| format!("[State {sid}, snd]\ntype = PlaySnd\ntrigger1 = AnimElem = {}\nvalue = {}{}, {}\n\n", s.at.max(1), if s.fight { "F" } else { "" }, s.snd[0], s.snd[1])).collect()
}

pub(crate) fn voice_and_traits_state(m: &NativeMove, sid: i32) -> String {
    let mut out = voice_state(m, sid);
    if let Some(p) = &m.parry {
        let sp = p.spark.unwrap_or(2);
        out += &format!("[State {sid}, parry]\ntype = ReversalDef\ntrigger1 = AnimElemNo(0) >= {} && AnimElemNo(0) <= {}\nreversal.attr = SCA,NA,SA,HA,NP,SP,HP\npausetime = 15, 15\nsparkno = {sp}\nhitsound = 5, 0\n\n", p.window[0], p.window[1]);
    }
    if let Some(ticks) = m.timestop {
        if ticks > 0 {
            out += &format!("[State {sid}, timestop]\ntype = Pause\ntrigger1 = AnimElem = 1\ntime = {ticks}\nmovetime = {ticks}\npausebg = 1\n\n");
        }
    }
    if m.burst == Some(true) {
        out += &format!("[State {sid}, burst_inv]\ntype = NotHitBy\ntrigger1 = 1\nvalue = SCA\ntime = 1\n\n[State {sid}, burst_push]\ntype = VelSet\ntrigger1 = Time = 0\nx = 0\ny = 0\n\n[State {sid}, burst_snd]\ntype = PlaySnd\ntrigger1 = Time = 0\nvalue = F5, 4\n\n");
    }
    if m.flight == Some(true) {
        out += &format!("[State {sid}, flight_hover]\ntype = VelSet\ntrigger1 = 1\nx = ifelse(command = \"holdfwd\", 3, ifelse(command = \"holdback\", -3, 0))\ny = ifelse(command = \"holdup\", -3, ifelse(command = \"holddown\", 3, 0))\n\n");
    }
    out
}

pub(super) fn awakening_palette(nc: &NativeChar, palette: Option<&Value>) -> Option<Value> {
    let awake = nc.awakening_palette.as_ref()?;
    let mut colors = palette
        .and_then(|p| p.get("colors").unwrap_or(p).as_object())
        .cloned()
        .unwrap_or_default();
    colors.extend(awake.get("colors").unwrap_or(awake).as_object()?.clone());
    colors.insert("_awakening".into(), Value::Bool(true));
    Some(Value::Object(colors))
}

pub(super) fn insert_voices(d: &mut CharDef, nc: &NativeChar) {
    for (key, wav) in crate::mugen_parity::pack_sounds(nc) {
        d.sounds.insert(key, wav);
    }
    if let Some(wav) = nc
        .awakening_sound
        .and_then(|[group, index]| d.sounds.get(&(group, index)).cloned())
    {
        d.sounds.insert(AWAKENING_SOUND, wav);
    }
}

pub fn anim_numbers(nc: &NativeChar) -> std::collections::HashMap<String, i32> {
    let mut anim_no = std::collections::HashMap::new();
    let mut used = std::collections::HashSet::new();
    for (name, a) in nc.anims.iter() {
        if let Some(pinned) = a.id.or_else(|| {
            super::STANDARD_ANIMS
                .iter()
                .find(|(n, _)| n == name)
                .map(|(_, v)| *v)
        }) {
            anim_no.insert(name.clone(), pinned);
            used.insert(pinned);
        }
    }
    let mut next = 1000;
    for (name, _) in nc.anims.iter() {
        if anim_no.contains_key(name) {
            continue;
        }
        while used.contains(&next) {
            next += 1;
        }
        anim_no.insert(name.clone(), next);
        used.insert(next);
        next += 1;
    }
    anim_no
}

pub(super) fn append_exotic(
    nc: &NativeChar,
    anim_no: &std::collections::HashMap<String, i32>,
    move_states: &std::collections::HashMap<String, i32>,
    commands: &mut Vec<ume_engine::commands::CommandDef>,
    movelist: &mut Vec<ume_engine::chardef::MoveInfo>,
    minus1: &mut String,
    minus2: &mut String,
    cns: &mut String,
) {
    let comp = crate::companions::compile(nc.helpers.as_ref(), anim_no, move_states, &nc.moves);
    commands.extend(comp.commands);
    *minus1 += &comp.minus1;
    *minus2 += &comp.minus2;
    *cns += &comp.states;
    movelist.extend(comp.movelist);
    crate::scripts::script_commands(nc.scripts.as_ref(), commands, movelist);
    *cns += &crate::boss_ui::boss_ui_cns(nc.boss_rules.as_ref());
}

#[cfg(all(test, fighters))]
mod tests {
    use super::AWAKENING_SOUND;

    #[test]
    fn only_the_fighter_that_declares_an_awakening_sound_plays_one() {
        let mut fighter: serde_json::Value =
            serde_json::from_str(include_str!("../../../assets/chars/kaito.json")).unwrap();
        let shouts = |fighter: &serde_json::Value| {
            let native = crate::parse_char(&fighter.to_string()).unwrap();
            crate::compile_native(&native, 1, false)
                .sounds
                .contains_key(&AWAKENING_SOUND)
        };
        fighter["awakeningSound"] = serde_json::json!([200, 0]);
        assert!(shouts(&fighter));
        fighter["id"] = "borrower".into();
        fighter["awakeningSound"] = serde_json::json!([9999, 0]);
        assert!(!shouts(&fighter));
        fighter.as_object_mut().unwrap().remove("awakeningSound");
        fighter["extends"] = "kaito".into();
        assert!(
            !shouts(&fighter),
            "a guest that borrows a kit does not borrow the shout"
        );
    }
}
