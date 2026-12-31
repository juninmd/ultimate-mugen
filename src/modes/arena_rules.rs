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

pub(crate) const TEAMS: [usize; 3] = [2, 3, 4];
pub(crate) const TEAMS_FOE_FLOOR: usize = 5;

pub(crate) fn fit_teams(teams: usize, foes: usize) -> usize {
    teams.min(foes + 1).max(2)
}

pub(crate) fn teams_line(teams: usize) -> String {
    let rivals = teams - 1;
    tr3(
        &format!("{teams} times: os inimigos se dividem em {rivals} times que também lutam entre si. Vence o último time de pé."),
        &format!("{teams} teams: the enemies split into {rivals} teams that also fight each other. The last team standing wins."),
        &format!("{teams} equipos: los enemigos se dividen en {rivals} equipos que también luchan entre sí. Gana el último equipo en pie."),
    )
    .to_string()
}

pub(crate) fn teams_title(teams: usize, ring_out: bool) -> String {
    let base = tr3(
        &format!("BATALHA DE {teams} TIMES"),
        &format!("{teams}-TEAM BATTLE"),
        &format!("BATALLA DE {teams} EQUIPOS"),
    )
    .to_string();
    if ring_out {
        format!("{base} · {}", banner_title())
    } else {
        base
    }
}

#[cfg(test)]
mod tests {
    use super::{fit_teams, TEAMS, TEAMS_FOE_FLOOR};

    #[test]
    fn teams_never_outnumber_the_enemies_plus_the_squad() {
        assert_eq!(fit_teams(4, 1), 2);
        assert_eq!(fit_teams(4, 2), 3);
        assert_eq!(fit_teams(3, 25), 3);
        assert!(TEAMS.iter().all(|&n| fit_teams(n, TEAMS_FOE_FLOOR) == n));
    }
}
