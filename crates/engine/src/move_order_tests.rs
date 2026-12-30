use super::*;
use crate::chardef::{CharDef, MoveInfo};

fn mugen_def() -> CharDef {
    let text = r#"
[Statedef -1]
[State -1, Jab]
type = ChangeState
trigger1 = command = "JAB"
value = 200
[State -1, Sweep]
type = ChangeState
trigger1 = command = "SWEEP"
trigger1 = power >= 0
value = 210
[State -1, Fireball]
type = ChangeState
trigger1 = command = "FIREBALL"
trigger1 = power >= 500
value = 1000
[State -1, Beam]
type = ChangeState
trigger1 = command = "BEAM"
trigger1 = power >= 1000
value = 1100
[State -1, Rush]
type = ChangeState
trigger1 = command = "RUSH"
trigger1 = power >= 300
value = 1200
[State -1, AiKick]
type = ChangeState
triggerall = ailevel > 0
trigger1 = command = "AI_KICK"
value = 1300

[Statedef 200]
type = S
anim = 200
poweradd = 10
[State 200, hit]
type = HitDef
attr = S, NA
[Statedef 210]
type = S
anim = 210
[State 210, hit]
type = HitDef
attr = S, NA
[Statedef 1000]
type = S
anim = 1000
poweradd = -500
[State 1000, shot]
type = Projectile
projanim = 1001
[Statedef 1100]
type = S
anim = 1100
poweradd = -1000
[State 1100, beam]
type = Helper
name = "Kamehameha Beam"
stateno = 1101
[Statedef 1101]
type = S
[State 1101, switch]
type = ChangeAnim
value = 1102
[State 1101, hit]
type = HitDef
attr = A, SP
[Statedef 1200]
type = S
anim = 1200
poweradd = -300
[State 1200, hit]
type = HitDef
attr = S, SA
[Statedef 1300]
type = S
anim = 1300
[State 1300, hit]
type = HitDef
attr = S, SA
"#;
    let mut def = CharDef::empty("mugen_test");
    crate::cns::parse_states(text, &mut def.states, true);
    for id in [200, 210, 1000, 1001, 1100, 1101, 1102, 1200, 1300] {
        def.sprites.insert(
            (0, id),
            crate::chardef::Sprite {
                image: None,
                width: 32.0,
                height: 32.0,
                axis_x: 16.0,
                axis_y: 32.0,
                scale: 1.0,
            },
        );
        let frame = crate::chardef::AnimFrame {
            group: 0,
            index: id,
            x: 0.0,
            y: 0.0,
            time: 4,
            flip_h: false,
            flip_v: false,
            blend: crate::chardef::Blend::None,
            alpha: None,
            xscale: 1.0,
            yscale: 1.0,
            angle: 0.0,
            clsn1: vec![],
            clsn2: vec![],
            interp: None,
        };
        def.anims.insert(
            id,
            crate::chardef::Animation {
                id,
                frames: vec![frame],
                loop_start: 0,
                total_time: 4,
            },
        );
    }
    def
}

fn mv(name: &str, command: &str, cost: f32) -> MoveInfo {
    MoveInfo {
        name: name.into(),
        input: "x".into(),
        command: command.into(),
        cost,
        drain: false,
        forms: u32::MAX,
        state: -1,
        description: String::new(),
    }
}

#[test]
fn sections_split_physical_energy_and_ai_and_sort_by_cost_then_name() {
    let def = mugen_def();
    let moves = vec![
        mv("Beam", "BEAM", 1000.0),
        mv("Fireball", "FIREBALL", 500.0),
        mv("Rush", "RUSH", 300.0),
        mv("Sweep", "SWEEP", 0.0),
        mv("Jab", "JAB", 0.0),
        mv("Ai Kick", "AI_KICK", 0.0),
    ];
    let sections = organize(&def, &moves);
    let names = |v: &[&MoveInfo]| v.iter().map(|m| m.name.clone()).collect::<Vec<_>>();
    assert_eq!(names(&sections.physical), vec!["Jab", "Sweep", "Rush"]);
    assert_eq!(names(&sections.energy), vec!["Fireball", "Beam"]);
    assert_eq!(names(&sections.ai), vec!["Ai Kick"]);
    assert_eq!(sections.playable_len(), 5);
}

#[test]
fn a_taunt_or_ai_named_command_is_ai_exclusive() {
    let def = mugen_def();
    let ai_named = mv("AI Charge", "AI_CHARGE", 0.0);
    let taunt = mv("Taunt", "TAUNT", 0.0);
    let moves = [ai_named, taunt];
    let sections = organize(&def, &moves);
    assert_eq!(sections.physical.len(), 1);
    assert_eq!(sections.physical[0].name, "Taunt");
    assert_eq!(sections.ai.len(), 1);
    assert_eq!(sections.ai[0].name, "AI Charge");
}

#[test]
fn energy_wins_from_projectile_helper_or_energy_names() {
    let def = mugen_def();
    for (command, expected) in [
        ("JAB", MoveCategory::Physical),
        ("SWEEP", MoveCategory::Physical),
        ("RUSH", MoveCategory::Physical),
        ("FIREBALL", MoveCategory::Energy),
        ("BEAM", MoveCategory::Energy),
        ("AI_KICK", MoveCategory::Physical),
    ] {
        let m = mv(command, command, 0.0);
        assert_eq!(category(&def, &m), expected, "{command}");
    }
    let aura = mv("Full Power Aura", "NOPE", 0.0);
    assert_eq!(category(&def, &aura), MoveCategory::Energy);
    let kick = mv("Thunder Kick", "NOPE", 0.0);
    assert_eq!(category(&def, &kick), MoveCategory::Physical);
}
