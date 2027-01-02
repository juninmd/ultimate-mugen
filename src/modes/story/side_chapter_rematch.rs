use super::side_chapter::{Kind, Scene};
use crate::i18n::tr3;
use crate::modes::rivalry;

pub const BIT: u8 = 5;

pub fn pending_bit(run: &super::StoryRun, hero_id: &str) -> Option<Kind> {
    if run.phase != super::Phase::Cleared || run.campfire != super::campfire::DONE {
        return None;
    }
    if run.side_seen & (1 << BIT) != 0 {
        return None;
    }
    let rec = rivalry::any_debt_for(hero_id)?;
    if rec.debt == 0 {
        return None;
    }
    Some(Kind::Rematch)
}

pub fn build(hero_id: &str, hero_name: &str) -> Scene {
    let hero = hero_name.trim();
    let hero = if hero.is_empty() { "Fighter" } else { hero };
    let rec = rivalry::any_debt_for(hero_id);
    let rival_id = rec.as_ref().map(|r| r.rival.as_str()).unwrap_or("rival");
    let rival_name = pretty_name(rival_id);
    let (title, subtitle) = (
        rivalry::vendetta::rematch_chapter_title().to_string(),
        rivalry::vendetta::rematch_chapter_subtitle().to_string(),
    );
    let debt = rec.as_ref().map(|r| r.debt).unwrap_or(1);
    let lines = vec![
        format!(
            "{rival_name}: {}",
            tr3(
                "Você me deixou caído, mas não me apagou. Eu voltei.",
                "You left me down, but not out. I'm back.",
                "Me dejaste caído, pero no fuera. Volví."
            )
        ),
        format!(
            "{hero}: {}",
            tr3(
                "Então essa dívida termina aqui, de pé e de frente.",
                "Then this debt ends here, standing and face to face.",
                "Entonces esta deuda termina aquí, de pie y de frente."
            )
        ),
        format!(
            "{rival_name}: {}",
            if debt > 1 {
                tr3(
                    "Não é só uma revanche — é tudo que ficou engasgado entre nós.",
                    "It's not just one rematch — it's everything stuck between us.",
                    "No es solo una revancha — es todo lo que quedó atorado entre nosotros.",
                )
            } else {
                tr3(
                    "Uma luta. Uma chance. Depois disso, o caminho muda.",
                    "One fight. One chance. After that, the road changes.",
                    "Una pelea. Una oportunidad. Después de eso, el camino cambia.",
                )
            }
        ),
    ];
    Scene {
        kind: Kind::Rematch,
        title,
        subtitle,
        hero: hero.to_string(),
        guest: rival_name,
        lines,
        reward_life: 0.04,
        reward_score: 350,
        stamp: tr3(
            "CAPÍTULO DE REVANCHE",
            "REMATCH CHAPTER",
            "CAPÍTULO DE REVANCHA",
        )
        .to_string(),
    }
}

fn pretty_name(id: &str) -> String {
    let id = crate::boss::clean_id(id);
    let name = id
        .split(|c| c == '_' || c == '-')
        .filter(|p| !p.is_empty())
        .map(|p| {
            let mut chars = p.chars();
            match chars.next() {
                Some(f) => f.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    if name.is_empty() {
        "Rival".to_string()
    } else {
        name
    }
}
