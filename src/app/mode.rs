#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    Arcade,
    Story,
    Survival,
    Cpu,
    Versus,
    PowerArena,
    Boss,
    Arena3d,
    Tower,
    Tournament,
    Training,
    Watch,
    TeamSeq,
    TeamSimul,
    TeamTag,
    TimeAttack,
}
impl Mode {
    pub(super) fn label(self) -> &'static str {
        crate::i18n::t(match self {
            Mode::Arcade => "mode.arcade",
            Mode::Story => return crate::i18n::tr("HISTÓRIA", "STORY"),
            Mode::Survival => "mode.survival",
            Mode::Cpu => "mode.cpu",
            Mode::Versus => "mode.versus",
            Mode::PowerArena => {
                return crate::i18n::tr3("ARENA DO PODER", "POWER ARENA", "ARENA DEL PODER")
            }
            Mode::Boss => return crate::i18n::tr3("MODO BOSS", "BOSS MODE", "MODO JEFE"),
            Mode::Arena3d => return crate::i18n::tr3("ARENA 3D", "3D ARENA", "ARENA 3D"),
            Mode::Tower => "mode.tower",
            Mode::Tournament => "mode.tournament",
            Mode::Training => "mode.training",
            Mode::Watch => "mode.watch",
            Mode::TeamSeq => "mode.team_seq",
            Mode::TeamSimul => "mode.team_simul",
            Mode::TeamTag => "mode.team_tag",
            Mode::TimeAttack => "mode.time_attack",
        })
    }
    /// Team size (1 for the regular modes).
    pub fn is_team(self) -> bool {
        matches!(
            self,
            Mode::TeamSeq | Mode::TeamSimul | Mode::TeamTag | Mode::PowerArena | Mode::Boss
        )
    }
    pub fn told_as_a_comic(self) -> bool {
        matches!(
            self,
            Mode::Arcade | Mode::Story | Mode::PowerArena | Mode::Boss
        )
    }
    pub fn arena_props(self) -> bool {
        !matches!(
            self,
            Mode::Cpu
                | Mode::Versus
                | Mode::Arena3d
                | Mode::Watch
                | Mode::TeamSeq
                | Mode::TeamSimul
                | Mode::TeamTag
                | Mode::TimeAttack
        )
    }
    /// Stable key used by replay files.
    pub fn key(self) -> &'static str {
        match self {
            Mode::Arcade => "Arcade",
            Mode::Story => "Story",
            Mode::Survival => "Survival",
            Mode::Cpu => "Cpu",
            Mode::Versus => "Versus",
            Mode::PowerArena => "PowerArena",
            Mode::Boss => "Boss",
            Mode::Arena3d => "Arena3d",
            Mode::Tower => "Tower",
            Mode::Tournament => "Tournament",
            Mode::Training => "Training",
            Mode::Watch => "Watch",
            Mode::TeamSeq => "TeamSeq",
            Mode::TeamSimul => "TeamSimul",
            Mode::TeamTag => "TeamTag",
            Mode::TimeAttack => "TimeAttack",
        }
    }
    pub fn from_key(key: &str) -> Mode {
        match key {
            "Arcade" => Mode::Arcade,
            "Story" => Mode::Story,
            "Survival" => Mode::Survival,
            "Versus" => Mode::Versus,
            "PowerArena" => Mode::PowerArena,
            "Boss" => Mode::Boss,
            "Arena3d" => Mode::Arena3d,
            "Tower" => Mode::Tower,
            "Tournament" => Mode::Tournament,
            "Training" => Mode::Training,
            "Watch" => Mode::Watch,
            "TeamSeq" => Mode::TeamSeq,
            "TeamSimul" => Mode::TeamSimul,
            "TeamTag" => Mode::TeamTag,
            "TimeAttack" => Mode::TimeAttack,
            _ => Mode::Cpu,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Mode;

    #[test]
    fn versus_family_fights_on_a_clean_stage_while_campaigns_keep_their_props() {
        for mode in [
            Mode::Cpu,
            Mode::Versus,
            Mode::Watch,
            Mode::TeamSeq,
            Mode::TeamSimul,
            Mode::TeamTag,
            Mode::TimeAttack,
        ] {
            assert!(!mode.arena_props(), "{mode:?}");
        }
        for mode in [
            Mode::Arcade,
            Mode::Story,
            Mode::Survival,
            Mode::Tower,
            Mode::Tournament,
        ] {
            assert!(mode.arena_props(), "{mode:?}");
        }
    }
}
