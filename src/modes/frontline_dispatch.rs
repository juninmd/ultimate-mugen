use crate::boss::clean_id;
use crate::i18n::{fill, tr3};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dispatch {
    pub line: String,
    pub threat: String,
}

pub fn due(last: Option<usize>, rung: usize, len: usize, boss: bool) -> bool {
    !boss && rung > 0 && rung < len && last != Some(rung)
}

fn names<'a>(hero: &'a str, foe: &'a str) -> [(&'a str, &'a str); 2] {
    [("hero", hero), ("foe", foe)]
}

fn hero_line(hero: &str) -> &'static str {
    match hero {
        "kaito" => tr3(
            "Sem hesitar, {hero}. O alvo {foe} está na linha de frente — abra caminho.",
            "No hesitation, {hero}. Target {foe} holds the front line — break through.",
            "Sin dudar, {hero}. El objetivo {foe} sostiene la línea del frente — ábrete paso.",
        ),
        "shion" => tr3(
            "Alvo confirmado: {foe}. {hero}, avance em silêncio e corte a linha.",
            "Target confirmed: {foe}. {hero}, advance in silence and cut the line.",
            "Objetivo confirmado: {foe}. {hero}, avanza en silencio y corta la línea.",
        ),
        "akio" => tr3(
            "Despacho relâmpago: {foe} bloqueia o setor. {hero}, atropela!",
            "Lightning dispatch: {foe} blocks the sector. {hero}, run them over!",
            "Despacho relámpago: {foe} bloquea el sector. {hero}, ¡atraviésalo!",
        ),
        "suzume" => tr3(
            "O santuário te envia, {hero}. Dissipe a sombra de {foe} na linha de frente.",
            "The shrine sends you, {hero}. Dispel {foe}'s shadow on the front line.",
            "El santuario te envía, {hero}. Disipa la sombra de {foe} en la línea del frente.",
        ),
        "bruno" => tr3(
            "Ordem do ringue: {hero}, cruza a linha e derruba {foe}. Sem recuo.",
            "Ring order: {hero}, cross the line and drop {foe}. No backing down.",
            "Orden del ring: {hero}, cruza la línea y derriba a {foe}. Sin retroceder.",
        ),
        "sylene" => tr3(
            "Decreto da coroa: {foe} está na sua rota, {hero}. Congele a frente.",
            "Crown decree: {foe} stands in your route, {hero}. Freeze the front.",
            "Decreto de la corona: {foe} está en tu ruta, {hero}. Congela el frente.",
        ),
        "volta" => tr3(
            "Alerta de sistema: {foe} detectado na linha. {hero}, descarregue!",
            "System alert: {foe} detected on the line. {hero}, discharge!",
            "Alerta del sistema: {foe} detectado en la línea. {hero}, ¡descarga!",
        ),
        "lian" => tr3(
            "O vento mudou, {hero}. {foe} guarda a frente — flua e atravesse.",
            "The wind has shifted, {hero}. {foe} guards the front — flow through.",
            "El viento cambió, {hero}. {foe} guarda el frente — fluye y atraviesa.",
        ),
        _ => tr3(
            "Despacho de frente: {hero}, seu próximo alvo é {foe}. Rompa a linha.",
            "Frontline dispatch: {hero}, your next target is {foe}. Break the line.",
            "Despacho de frente: {hero}, tu próximo objetivo es {foe}. Rompe la línea.",
        ),
    }
}

fn threat_line(remaining: usize) -> &'static str {
    if remaining <= 1 {
        tr3(
            "A linha final está logo à frente. O chefe aguarda.",
            "The final line is just ahead. The boss awaits.",
            "La línea final está justo adelante. El jefe espera.",
        )
    } else if remaining <= 3 {
        tr3(
            "A pressão aumenta. Poucas lutas separam você do topo.",
            "Pressure rises. Few fights remain before the top.",
            "La presión aumenta. Quedan pocas peleas antes de la cima.",
        )
    } else {
        tr3(
            "Mantenha o ritmo. A linha de frente ainda é longa.",
            "Hold the pace. The front line is still long.",
            "Mantén el ritmo. La línea del frente aún es larga.",
        )
    }
}

pub fn compose(hero_id: &str, hero: &str, foe: &str, rung: usize, total: usize) -> Dispatch {
    let hero_id = clean_id(hero_id);
    let n = names(hero, foe);
    let remaining = total.saturating_sub(rung + 1);
    Dispatch {
        line: fill(hero_line(hero_id), &n),
        threat: fill(threat_line(remaining), &[]),
    }
}

#[cfg(test)]
mod tests {
    use super::{compose, due};

    #[test]
    fn due_only_on_regular_mid_ladder_rungs() {
        assert!(!due(None, 0, 8, false));
        assert!(due(None, 1, 8, false));
        assert!(due(Some(1), 2, 8, false));
        assert!(!due(Some(2), 2, 8, false));
        assert!(!due(None, 3, 8, true));
        assert!(!due(None, 8, 8, false));
    }

    #[test]
    fn compose_mentions_names_and_threat() {
        let d = compose("umf:kaito", "Kaito", "Bruno", 2, 8);
        assert!(d.line.contains("Kaito"));
        assert!(d.line.contains("Bruno"));
        assert!(!d.threat.is_empty());
        let near = compose("umf:kaito", "Kaito", "Oboro", 7, 8);
        assert!(near.threat.contains("chefe") || near.threat.contains("boss") || near.threat.contains("jefe"));
    }
}
