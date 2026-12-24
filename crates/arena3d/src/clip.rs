#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Clip {
    Idle,
    SlashA,
    RestA,
    SlashB,
    RestB,
    SlashC,
    Cleave,
    Rush,
    Block,
    JumpStart,
    Hover,
    JumpLand,
    Slide,
    Jog,
    Sprint,
    Launched,
    HitHead,
    HitChest,
    GetUp,
    GuardBreak,
    Victory,
    Defeat,
}

impl Clip {
    pub const ALL: [Clip; 22] = [
        Clip::Idle,
        Clip::SlashA,
        Clip::RestA,
        Clip::SlashB,
        Clip::RestB,
        Clip::SlashC,
        Clip::Cleave,
        Clip::Rush,
        Clip::Block,
        Clip::JumpStart,
        Clip::Hover,
        Clip::JumpLand,
        Clip::Slide,
        Clip::Jog,
        Clip::Sprint,
        Clip::Launched,
        Clip::HitHead,
        Clip::HitChest,
        Clip::GetUp,
        Clip::GuardBreak,
        Clip::Victory,
        Clip::Defeat,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Clip::Idle => "Sword_Idle",
            Clip::SlashA => "Sword_Regular_A",
            Clip::RestA => "Sword_Regular_A_Rec",
            Clip::SlashB => "Sword_Regular_B",
            Clip::RestB => "Sword_Regular_B_Rec",
            Clip::SlashC => "Sword_Regular_C",
            Clip::Cleave => "Sword_Attack",
            Clip::Rush => "Sword_Dash_RM",
            Clip::Block => "Sword_Block",
            Clip::JumpStart => "NinjaJump_Start",
            Clip::Hover => "NinjaJump_Idle_Loop",
            Clip::JumpLand => "NinjaJump_Land",
            Clip::Slide => "Slide_Loop",
            Clip::Jog => "Jog_Fwd_Loop",
            Clip::Sprint => "Sprint_Loop",
            Clip::Launched => "Hit_Knockback",
            Clip::HitHead => "Hit_Head",
            Clip::HitChest => "Hit_Chest",
            Clip::GetUp => "LayToIdle",
            Clip::GuardBreak => "Idle_Shield_Break",
            Clip::Victory => "Idle_FoldArms_Loop",
            Clip::Defeat => "Death01",
        }
    }

    fn seconds(self) -> f32 {
        match self {
            Clip::SlashA => 0.4333,
            Clip::RestA => 0.9667,
            Clip::SlashB => 0.5333,
            Clip::RestB => 1.0333,
            Clip::SlashC => 2.0000,
            Clip::Rush => 1.5667,
            Clip::Block => 1.2333,
            _ => 1.0,
        }
    }

    fn travel(self) -> &'static [f32] {
        match self {
            Clip::SlashA => &[
                -0.066, -0.066, 0.045, 0.168, 0.293, 0.415, 0.527, 0.605, 0.669, 0.72, 0.755,
                0.771, 0.764, 0.758,
            ],
            Clip::SlashB => &[
                0.75, 0.735, 0.715, 0.694, 0.678, 0.673, 0.679, 0.693, 0.71, 0.723, 0.728, 0.727,
                0.723, 0.718, 0.712, 0.705, 0.697,
            ],
            Clip::SlashC => &[
                0.719, 0.719, 0.732, 0.77, 0.833, 0.922, 1.035, 1.169, 1.306, 1.425, 1.509, 1.562,
                1.594, 1.614, 1.633, 1.659, 1.703, 1.77, 1.853, 1.94, 2.022, 2.087, 2.13, 2.156,
                2.17, 2.175, 2.175, 2.174, 2.169, 2.164, 2.157, 2.152, 2.148, 2.146, 2.147, 2.15,
                2.155, 2.161, 2.168, 2.176, 2.183, 2.19, 2.196, 2.2, 2.204, 2.205, 2.206, 2.207,
                2.208, 2.209, 2.211, 2.215, 2.221, 2.227, 2.235, 2.243, 2.251, 2.259, 2.266, 2.271,
                2.275,
            ],
            Clip::Rush => &[
                0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.834, 1.613, 2.281, 2.785, 3.069, 3.212, 3.332,
                3.429, 3.508, 3.569, 3.614, 3.647, 3.669, 3.683, 3.689, 3.692, 3.692, 3.692, 3.692,
                3.692, 3.692, 3.692, 3.692, 3.692, 3.692, 3.692, 3.692, 3.692, 3.692, 3.692, 3.692,
                3.692, 3.692, 3.692, 3.692, 3.692, 3.692, 3.692, 3.692, 3.692, 3.692,
            ],
            _ => &[],
        }
    }

    pub fn root_offset(self, time: f32) -> f32 {
        let curve = self.travel();
        if curve.is_empty() {
            return 0.0;
        }
        let at = (time / self.seconds()).clamp(0.0, 1.0) * (curve.len() - 1) as f32;
        let low = at as usize;
        let high = (low + 1).min(curve.len() - 1);
        curve[low] + (curve[high] - curve[low]) * (at - low as f32)
    }
}
