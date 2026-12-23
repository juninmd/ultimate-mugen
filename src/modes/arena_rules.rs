use crate::i18n::tr3;

pub(crate) fn rule_line(ring_out: bool) -> String {
    if ring_out {
        tr3(
            "Queda: ninguém cai por vida. Quanto menos vida, mais longe cada golpe arremessa; só sai quem cai da arena.",
            "Ring out: no one is knocked out by life. The less life left, the farther each hit launches; only falling off the arena eliminates.",
            "Caída: nadie cae por vida. Cuanta menos vida, más lejos lanza cada golpe; solo sale quien cae de la arena.",
        )
    } else {
        tr3(
            "Vida: sai quem perde toda a vida ou cai da arena.",
            "Life: a fighter is out when their life runs out or they fall off the arena.",
            "Vida: sale quien pierde toda la vida o cae de la arena.",
        )
    }
    .to_string()
}

pub(crate) fn banner_title() -> &'static str {
    tr3("SÓ VALE QUEDA", "RING OUT ONLY", "SOLO VALE CAÍDA")
}
