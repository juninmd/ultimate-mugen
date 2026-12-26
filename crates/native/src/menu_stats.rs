use super::types::NativeChar;

impl NativeChar {
    pub fn menu_stats(&self) -> (f64, f64, f64) {
        let fixed = |key: &str| {
            let constants = &self.mugen.as_ref()?.constants;
            constants.iter().find(|(name, _)| name.eq_ignore_ascii_case(key)).map(|(_, value)| *value)
        };
        (
            fixed("data.attack").or(self.stats.attack).unwrap_or(100.0),
            fixed("data.life").or(self.stats.life).unwrap_or(1000.0),
            fixed("velocity.walk.fwd.x").or(self.stats.walk.map(|walk| walk[0])).unwrap_or(2.4),
        )
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_menu_shows_the_constants_the_fight_uses() {
        let sheet = |extra: &str| format!(r#"{{"format":"umf/2","id":"x","name":"X","series":"","author":"","color":"","art":{{"type":"sprites"}},"stats":{{"attack":80,"life":900}},"anims":{{}},"moves":[]{extra}}}"#);
        let plain = crate::parse_char(&sheet("")).unwrap();
        assert_eq!(plain.menu_stats(), (80.0, 900.0, 2.4));
        let converted = crate::parse_char(&sheet(r#","mugen":{"cns":{"name":"","text":""},"cmd":{"name":"","text":""},"anims":{},"constants":{"Data.Attack":200}}"#)).unwrap();
        assert_eq!(converted.menu_stats(), (200.0, 900.0, 2.4));
    }
}
