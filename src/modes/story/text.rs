use crate::i18n::tr;

pub fn lookup(key: &str) -> Option<&'static str> {
    match key {
        "menu.story" => Some(menu_title()),
        "desc.story" => Some(menu_description()),
        _ => None,
    }
}

pub fn menu_title() -> &'static str {
    tr("História", "Story")
}

pub fn menu_description() -> &'static str {
    tr(
        "Pancadaria: ondas de capangas e um chefe por fase",
        "Brawler stages: thug waves and a boss per stage",
    )
}

pub fn campaign_title() -> &'static str {
    super::script::active().title(crate::i18n::get())
}

pub fn stage_title(stage: usize) -> &'static str {
    let scripted = super::script::active().stage_title(stage, crate::i18n::get());
    if !scripted.is_empty() {
        return scripted;
    }
    match stage {
        0 => tr("BECOS DA CIDADE", "BACK ALLEYS"),
        1 => tr("METRÔ", "SUBWAY"),
        2 => tr("BAMBUZAL", "BAMBOO GROVE"),
        3 => tr("ÁREA INDUSTRIAL", "INDUSTRIAL AREA"),
        _ => tr("COBERTURA DO CHEFÃO", "KINGPIN ROOFTOP"),
    }
}

pub fn stage_label(stage: usize) -> String {
    format!("{} {}", tr("FASE", "STAGE"), stage + 1)
}

pub fn wave_label(wave: usize, total: usize, boss: bool) -> String {
    if boss {
        return tr("CHEFE", "BOSS").to_string();
    }
    format!("{} {}/{}", tr("ONDA", "WAVE"), wave + 1, total)
}

pub fn go() -> &'static str {
    tr("VAI!", "GO!")
}

pub fn boss_banner() -> &'static str {
    tr("CHEFE DA FASE", "STAGE BOSS")
}

pub fn press_start() -> &'static str {
    tr("Pressione OK para começar", "Press OK to begin")
}

pub fn stage_clear() -> &'static str {
    tr("FASE CONCLUÍDA", "STAGE CLEAR")
}

pub fn story_clear() -> &'static str {
    tr("HISTÓRIA CONCLUÍDA", "STORY COMPLETE")
}

pub fn game_over() -> &'static str {
    tr("FIM DE JOGO", "GAME OVER")
}

pub fn knocked_out() -> &'static str {
    crate::i18n::tr3("NOCAUTEADO", "KNOCKED OUT", "NOQUEADO")
}

pub fn continue_with_credit() -> &'static str {
    crate::i18n::tr3(
        "Continuar (usa 1 crédito)",
        "Continue (uses 1 credit)",
        "Continuar (usa 1 crédito)",
    )
}

pub fn quit_label() -> &'static str {
    tr("Menu", "Menu")
}

pub fn score_line(score: i64) -> String {
    format!("{} {}", score, tr("PONTOS", "POINTS"))
}

pub fn tally_line(tally: &super::StageTally) -> String {
    format!(
        "{} +{}   {} +{}",
        tr("BÔNUS DE FASE", "STAGE BONUS"),
        tally.clear,
        tr("VIDA", "LIFE"),
        tally.life
    )
}

pub fn credits_line(credits: u8) -> String {
    format!("{} {}", tr("CRÉDITOS", "CREDITS"), credits)
}

pub fn hud(stage: usize, wave: usize, total: usize, boss: bool, score: i64) -> String {
    format!(
        "{} · {} · {}",
        stage_label(stage),
        wave_label(wave, total, boss),
        score_line(score)
    )
}

pub fn bonus_banner() -> &'static str {
    tr("FASE BÔNUS", "BONUS STAGE")
}

pub fn bonus_goal(solid: bool) -> &'static str {
    if solid {
        tr("DESTRUA O CARRO!", "WRECK THE CAR!")
    } else {
        tr("QUEBRE TUDO!", "BREAK EVERYTHING!")
    }
}

pub fn bonus_cleared() -> &'static str {
    tr("PERFEITO!", "PERFECT!")
}

pub fn bonus_timeout() -> &'static str {
    tr("TEMPO ESGOTADO", "TIME UP")
}

pub fn bonus_time_left(seconds: i32) -> String {
    format!("{} {}s", tr("BÔNUS DE TEMPO", "TIME BONUS"), seconds)
}

pub fn bonus_hud(left: usize, total: usize) -> String {
    format!(
        "{} · {}/{}",
        tr("BÔNUS", "BONUS"),
        total - left.min(total),
        total
    )
}
