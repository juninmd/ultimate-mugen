use super::types::{NativeChar, NativeMove, ProjectileSpec};
use ume_engine::loader::local_size;

const NOMINAL_SUPER: f64 = 760.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MenuStats {
    pub attack: f64,
    pub life: f64,
    pub walk: f64,
    pub power: f64,
}

impl MenuStats {
    pub fn without_moves(attack: f64, life: f64, walk: f64) -> Self {
        MenuStats {
            attack,
            life,
            walk,
            power: NOMINAL_SUPER * attack / 100.0,
        }
    }
}

fn shot_damage(shot: &ProjectileSpec) -> f64 {
    let volleys = shot.repeat.as_ref().map_or(1, |repeat| repeat.count.max(1));
    f64::from(shot.damage) * f64::from(shot.hits.unwrap_or(1).max(1)) * f64::from(volleys)
}

fn damage(mv: &NativeMove) -> f64 {
    let blows: f64 = mv.hits.iter().map(|hit| f64::from(hit.damage)).sum();
    let shots: f64 = mv
        .projectile
        .iter()
        .flat_map(|shots| shots.to_vec())
        .map(|shot| shot_damage(&shot))
        .sum();
    blows
        + shots
        + mv.throw
            .as_ref()
            .map_or(0.0, |throw| f64::from(throw.damage))
}

impl NativeChar {
    pub fn menu_stats(&self) -> MenuStats {
        let fixed = |key: &str| {
            let constants = &self.mugen.as_ref()?.constants;
            constants
                .iter()
                .find(|(name, _)| name.eq_ignore_ascii_case(key))
                .map(|(_, value)| *value)
        };
        let fight_attack = fixed("data.attack").or(self.stats.attack).unwrap_or(100.0);
        let attack = self.stats.attack.unwrap_or(fight_attack);
        let life = fixed("data.life").or(self.stats.life).unwrap_or(1000.0);
        let units = self.mugen.as_ref().map_or(1.0, |spec| {
            320.0 / f64::from(local_size(spec.drawing_size().as_deref()).0)
        });
        let walk = fixed("velocity.walk.fwd.x")
            .map(|walk| walk * units)
            .or(self.stats.walk.map(|walk| walk[0]))
            .unwrap_or(2.4);
        let strongest = self
            .moves
            .iter()
            .filter(|mv| mv.kind == "super")
            .map(damage)
            .fold(0.0, f64::max);
        let counted = Some(strongest * fight_attack / 100.0).filter(|power| *power > 0.0);
        let power = self.stats.super_damage.or(counted);
        MenuStats {
            power: power.unwrap_or(MenuStats::without_moves(attack, life, walk).power),
            attack,
            life,
            walk,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sheet(stats: &str, moves: &str, extra: &str) -> MenuStats {
        let json = format!(
            r#"{{"format":"umf/2","id":"x","name":"X","series":"","author":"","color":"","art":{{"type":"sprites"}},"stats":{{{stats}}},"anims":{{}},"moves":[{moves}]{extra}}}"#
        );
        crate::parse_char(&json).unwrap().menu_stats()
    }

    const CONVERTED: &str = r#","mugen":{"cns":{"name":"","text":""},"cmd":{"name":"","text":""},"anims":{},"scale":2,"constants":{"Data.Attack":200,"data.life":1040,"velocity.walk.fwd.x":2}}"#;

    #[test]
    fn a_converted_fighter_shows_its_level_and_not_the_scale_of_its_author() {
        let shown = sheet(r#""attack":80,"life":900"#, "", CONVERTED);
        assert_eq!((shown.attack, shown.life, shown.walk), (80.0, 1040.0, 4.0));
        let plain = sheet(r#""attack":80,"life":900"#, "", "");
        assert_eq!((plain.attack, plain.life, plain.walk), (80.0, 900.0, 2.4));
    }

    #[test]
    fn power_is_the_strongest_super_as_the_fight_deals_it() {
        let moves = r#"{"id":"a","name":"A","input":"a","kind":"super","anim":"0","hits":[{"at":1,"damage":100},{"at":2,"damage":50}],"throw":{"damage":30}},
            {"id":"b","name":"B","input":"b","kind":"super","anim":"0","projectile":{"at":1,"anim":"0","speed":[1,0],"offset":[0,0],"damage":40,"hits":3,"repeat":{"count":2}}},
            {"id":"c","name":"C","input":"c","kind":"special","anim":"0","hits":[{"at":1,"damage":900}]}"#;
        assert_eq!(sheet(r#""attack":100"#, moves, "").power, 240.0);
        assert_eq!(sheet(r#""attack":80"#, moves, CONVERTED).power, 480.0);
        assert_eq!(
            sheet(r#""attack":80,"superDamage":1060"#, moves, CONVERTED).power,
            1060.0
        );
        assert_eq!(sheet(r#""attack":50"#, "", "").power, 380.0);
    }
}
