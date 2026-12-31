use serde_json::{json, Map, Value};
use ume_engine::matchs::{Edge, FateRule, GrudgeRule, KnockdownRule, KnockdownScope};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StoredRules {
    pub rounds_to_win: i32,
    pub round_ticks: i32,
    pub life_percent: u32,
    pub single_round: bool,
    pub classic_pushbox: bool,
    pub knockdown: KnockdownRule,
    pub team_life_share: bool,
    pub game_speed: f32,
    pub final_boss: bool,
    pub grudge: Option<GrudgeRule>,
    pub fate: FateRule,
}

impl Default for StoredRules {
    fn default() -> Self {
        StoredRules {
            rounds_to_win: 0,
            round_ticks: 0,
            life_percent: 0,
            single_round: false,
            classic_pushbox: false,
            knockdown: KnockdownRule::OFF,
            team_life_share: false,
            game_speed: 0.0,
            final_boss: false,
            grudge: None,
            fate: FateRule::default(),
        }
    }
}

fn scope_name(scope: KnockdownScope) -> &'static str {
    match scope {
        KnockdownScope::Off => "off",
        KnockdownScope::Native => "native",
        KnockdownScope::All => "all",
    }
}

fn scope_of(name: &str) -> KnockdownScope {
    match name {
        "native" => KnockdownScope::Native,
        "all" => KnockdownScope::All,
        _ => KnockdownScope::Off,
    }
}

fn int(o: Option<&Map<String, Value>>, key: &str, default: i32) -> i32 {
    o.and_then(|o| o.get(key))
        .and_then(Value::as_i64)
        .map(|v| v as i32)
        .unwrap_or(default)
}

fn flag(o: Option<&Map<String, Value>>, key: &str, default: bool) -> bool {
    o.and_then(|o| o.get(key))
        .and_then(Value::as_bool)
        .unwrap_or(default)
}

fn real(o: Option<&Map<String, Value>>, key: &str, default: f32) -> f32 {
    o.and_then(|o| o.get(key))
        .and_then(Value::as_f64)
        .map(|f| f as f32)
        .unwrap_or(default)
}

fn edge_numbers(edge: Edge) -> [i32; 4] {
    [
        edge.attack.into(),
        edge.life.into(),
        edge.guard.into(),
        edge.charged.into(),
    ]
}

fn fate_numbers(fate: FateRule) -> Vec<i32> {
    let own = [i32::from(fate.oaths), i32::from(fate.shade)];
    own.into_iter()
        .chain(edge_numbers(fate.hero))
        .chain(edge_numbers(fate.rival))
        .chain([fate.nightmare.into()])
        .collect()
}

fn fate_of(stored: Option<&Value>) -> FateRule {
    let at = |index: usize| {
        stored
            .and_then(|list| list.get(index))
            .and_then(Value::as_i64)
            .unwrap_or(0)
    };
    let percent = |index: usize| at(index).clamp(-90, 100) as i8;
    let edge = |first: usize| Edge {
        attack: percent(first),
        life: percent(first + 1),
        guard: percent(first + 2),
        charged: at(first + 3) == 1,
    };
    FateRule {
        oaths: at(0).clamp(0, 8) as u8,
        shade: at(1) == 1,
        hero: edge(2),
        rival: edge(6),
        nightmare: at(10) == 1,
    }
}

impl StoredRules {
    pub fn to_json(&self) -> Value {
        json!({
            "rounds_to_win": self.rounds_to_win,
            "round_ticks": self.round_ticks,
            "life_percent": self.life_percent,
            "single_round": self.single_round,
            "classic_pushbox": self.classic_pushbox,
            "knockdown_scope": scope_name(self.knockdown.scope),
            "knockdown_threshold": self.knockdown.threshold_percent,
            "team_life_share": self.team_life_share,
            "game_speed": self.game_speed,
            "final_boss": self.final_boss,
            "grudge_first": self.grudge.map_or(0, |rule| rule.first),
            "grudge_level": self.grudge.map_or(0, |rule| rule.level),
            "fate": fate_numbers(self.fate),
        })
    }

    pub fn from_json(r: Option<&Map<String, Value>>) -> Self {
        let scope = scope_of(
            r.and_then(|r| r.get("knockdown_scope"))
                .and_then(Value::as_str)
                .unwrap_or("off"),
        );
        StoredRules {
            rounds_to_win: int(r, "rounds_to_win", 2),
            round_ticks: int(r, "round_ticks", 99 * 60),
            life_percent: int(r, "life_percent", 100).max(0) as u32,
            single_round: flag(r, "single_round", false),
            classic_pushbox: flag(r, "classic_pushbox", true),
            knockdown: KnockdownRule {
                scope,
                threshold_percent: real(r, "knockdown_threshold", 0.0),
            },
            team_life_share: flag(r, "team_life_share", true),
            game_speed: real(r, "game_speed", 1.0),
            final_boss: flag(r, "final_boss", false),
            grudge: Some(int(r, "grudge_level", 0))
                .filter(|level| *level > 0)
                .map(|level| {
                    GrudgeRule::new(
                        int(r, "grudge_first", 0).clamp(0, 255) as u8,
                        level.min(255) as u8,
                    )
                }),
            fate: fate_of(r.and_then(|r| r.get("fate"))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replays_saved_before_the_rule_existed_replay_with_classic_knockdowns() {
        let old = json!({ "rounds_to_win": 2, "classic_pushbox": true });
        let rules = StoredRules::from_json(old.as_object());
        assert_eq!(rules.knockdown.scope, KnockdownScope::Off);
    }

    #[test]
    fn the_knockdown_rule_survives_a_save_and_load() {
        let rules = StoredRules {
            knockdown: KnockdownRule {
                scope: KnockdownScope::All,
                threshold_percent: 24.0,
            },
            ..StoredRules::from_json(None)
        };
        let back = StoredRules::from_json(rules.to_json().as_object());
        assert_eq!(back.knockdown, rules.knockdown);
    }

    #[test]
    fn a_final_boss_replay_keeps_the_stronger_second_round_and_old_replays_do_not_gain_it() {
        let rules = StoredRules {
            final_boss: true,
            ..StoredRules::from_json(None)
        };
        assert!(StoredRules::from_json(rules.to_json().as_object()).final_boss);
        assert!(!StoredRules::from_json(json!({ "rounds_to_win": 2 }).as_object()).final_boss);
    }

    #[test]
    fn a_fight_against_the_nemesis_replays_with_the_same_techniques() {
        let rules = StoredRules {
            grudge: Some(GrudgeRule::new(2, 4)),
            ..StoredRules::from_json(None)
        };
        assert_eq!(
            StoredRules::from_json(rules.to_json().as_object()).grudge,
            rules.grudge
        );
        assert_eq!(
            StoredRules::from_json(json!({ "rounds_to_win": 2 }).as_object()).grudge,
            None
        );
    }

    #[test]
    fn the_choices_of_an_arcade_climb_replay_with_the_same_numbers() {
        let hero = Edge {
            attack: 24,
            life: -25,
            guard: 0,
            charged: true,
        };
        let rival = Edge {
            attack: 15,
            life: 20,
            guard: -20,
            charged: false,
        };
        let rules = StoredRules {
            fate: FateRule {
                oaths: 2,
                hero,
                rival,
                shade: true,
                nightmare: true,
            },
            ..StoredRules::from_json(None)
        };
        assert_eq!(
            StoredRules::from_json(rules.to_json().as_object()).fate,
            rules.fate
        );
        assert_eq!(
            StoredRules::from_json(json!({ "rounds_to_win": 2 }).as_object()).fate,
            FateRule::default()
        );
        assert_eq!(
            StoredRules::from_json(json!({ "fate": [900, 1, 5000, "x"] }).as_object())
                .fate
                .hero
                .attack,
            100
        );
    }
}
