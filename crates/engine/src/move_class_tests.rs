use super::*;
use crate::chardef::{AnimFrame, Animation, Blend, CharDef, MoveInfo, Sprite};

fn def_with(text: &str) -> CharDef {
    let mut def = CharDef::empty("test");
    crate::cns::parse_states(text, &mut def.states, true);
    def.anims.insert(
        1,
        Animation {
            id: 1,
            frames: vec![AnimFrame {
                group: 0,
                index: 1,
                x: 0.0,
                y: 0.0,
                time: 2,
                flip_h: false,
                flip_v: false,
                blend: Blend::None,
                alpha: None,
                xscale: 1.0,
                yscale: 1.0,
                angle: 0.0,
                clsn1: vec![],
                clsn2: vec![],
                interp: None,
            }],
            loop_start: 0,
            total_time: 2,
        },
    );
    def.sprites.insert(
        (0, 1),
        Sprite {
            image: None,
            width: 40.0,
            height: 40.0,
            axis_x: 20.0,
            axis_y: 40.0,
            scale: 1.0,
        },
    );
    def
}

fn mv(name: &str, command: &str) -> MoveInfo {
    MoveInfo {
        name: name.into(),
        input: "x".into(),
        command: command.into(),
        cost: 0.0,
        drain: false,
        forms: u32::MAX,
        state: -1,
        description: String::new(),
    }
}

#[test]
fn projectiles_and_projectile_helpers_are_energy() {
    let def = def_with(
        "[Statedef -1]\n[State -1, shot]\ntype = ChangeState\ntrigger1 = command = \"SHOT\"\nvalue = 1000\n[State -1, beam]\ntype = ChangeState\ntrigger1 = command = \"BEAM\"\nvalue = 1100\n\n[Statedef 1000]\ntype = S\nanim = 1\n[State 1000, proj]\ntype = Projectile\nprojanim = 1\n\n[Statedef 1100]\ntype = S\nanim = 1\n[State 1100, helper]\ntype = Helper\nstateno = 1101\n[Statedef 1101]\ntype = S\nanim = 1\n[State 1101, hit]\ntype = HitDef\nattr = A, SP\n",
    );
    assert_eq!(category(&def, &mv("Shot", "SHOT")), MoveCategory::Energy);
    assert_eq!(category(&def, &mv("Beam", "BEAM")), MoveCategory::Energy);
}

#[test]
fn normal_close_attacks_and_physical_helpers_stay_physical() {
    let def = def_with(
        "[Statedef -1]\n[State -1, jab]\ntype = ChangeState\ntrigger1 = command = \"JAB\"\nvalue = 200\n[State -1, throw]\ntype = ChangeState\ntrigger1 = command = \"THROW\"\nvalue = 300\n\n[Statedef 200]\ntype = S\nanim = 1\n[State 200, hit]\ntype = HitDef\nattr = S, NA\n[Statedef 300]\ntype = S\nanim = 1\n[State 300, hit]\ntype = HitDef\nattr = S, NT\n",
    );
    let jab = mv("Quick Jab", "JAB");
    let throw = mv("Titan Throw", "THROW");
    assert_eq!(category(&def, &jab), MoveCategory::Physical);
    assert_eq!(category(&def, &throw), MoveCategory::Physical);
}

#[test]
fn energy_aura_names_and_damaging_helper_constructs_are_energy() {
    let def = def_with(
        "[Statedef -1]\n[State -1, charge]\ntype = ChangeState\ntrigger1 = command = \"AURA\"\nvalue = 1200\n[State -1, dragon]\ntype = ChangeState\ntrigger1 = command = \"DRAGON\"\nvalue = 1300\n\n[Statedef 1200]\ntype = S\nanim = 1\n[State 1200, aura]\ntype = Helper\nname = \"Full Power Aura\"\nstateno = 1201\n[Statedef 1201]\ntype = S\nanim = 1\n\n[Statedef 1300]\ntype = S\nanim = 1\n[State 1300, dragon]\ntype = Helper\nname = \"Golden Dragon\"\nstateno = 1301\n[Statedef 1301]\ntype = S\nanim = 1\n[State 1301, hit]\ntype = HitDef\nattr = A, HA\n",
    );
    assert_eq!(
        category(&def, &mv("Full Power", "AURA")),
        MoveCategory::Energy
    );
    assert_eq!(
        category(&def, &mv("Dragon Fist", "DRAGON")),
        MoveCategory::Energy
    );
}

#[test]
fn fallback_names_use_word_boundaries_for_ki() {
    assert!(has_energy_word("Rajada de Ki"));
    assert!(has_energy_word("Kamehameha Instantâneo"));
    assert!(has_energy_word("Full Power Aura"));
    assert!(!has_energy_word("Thunder Kick"));
    assert!(!has_energy_word("Strike Rush"));
}

#[test]
fn power_bookkeeping_labels_do_not_make_a_physical_rush_energy() {
    let def = def_with(
        "[Statedef -1]\n[State -1, rush]\ntype = ChangeState\ntrigger1 = command = \"RUSH\"\nvalue = 3600\n\n[Statedef 3600]\ntype = S\n[State 3600, Spend The Ki]\ntype = PowerAdd\ntrigger1 = Time = 0\nvalue = -500\n[State 3600, hit]\ntype = HitDef\nattr = S, SA\n",
    );
    assert_eq!(
        category(&def, &mv("Meteor Rush", "RUSH")),
        MoveCategory::Physical
    );
}
