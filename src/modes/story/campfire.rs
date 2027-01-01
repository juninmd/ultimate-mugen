use super::StoryRun;
use crate::i18n::tr3;

pub const DONE: u8 = 2;

#[derive(Clone, Copy)]
pub enum Boon {
    Rest,
    Sharpen,
}

impl Boon {
    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            1 => Some(Boon::Rest),
            2 => Some(Boon::Sharpen),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Boon::Rest => tr3("DESCANSAR NA FOGUEIRA", "REST BY THE FIRE", "DESCANSAR JUNTO AL FUEGO"),
            Boon::Sharpen => tr3("AFIAR A LÂMINA", "SHARPEN THE BLADE", "AFILAR LA HOJA"),
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            Boon::Rest => tr3(
                "Recupera mais vida antes do próximo ato.",
                "Recover extra life before the next act.",
                "Recupera más vida antes del próximo acto.",
            ),
            Boon::Sharpen => tr3(
                "Converte a adrenalina em pontos e impulso.",
                "Turn the adrenaline into score and momentum.",
                "Convierte la adrenalina en puntos e impulso.",
            ),
        }
    }
}

pub fn pending(run: &StoryRun) -> bool {
    run.campfire == 1
}

pub fn start(run: &mut StoryRun) {
    if run.campfire == 0 {
        run.campfire = 1;
    }
}

pub fn finish(run: &mut StoryRun) {
    run.campfire = DONE;
}

pub fn hero_line(hero_id: &str, hero_name: &str) -> String {
    let id = hero_id.strip_prefix("umf:").unwrap_or(hero_id);
    match id {
        "kfm" | "kungfumaster" => tr3(
            "Cada vitória pesa nos punhos. Mas a rua ainda chama.",
            "Every win weighs on my fists. But the street still calls.",
            "Cada victoria pesa en mis puños. Pero la calle aún llama.",
        )
        .to_string(),
        "oboro" => tr3(
            "A sombra recua, mas não desaparece. Eu sigo.",
            "The shadow retreats, but it does not vanish. I move on.",
            "La sombra retrocede, pero no desaparece. Sigo adelante.",
        )
        .to_string(),
        _ => {
            let name = hero_name.trim();
            if name.is_empty() {
                return tr3(
                    "A luta acabou. O caminho, não.",
                    "The fight is over. The road is not.",
                    "La pelea terminó. El camino, no.",
                )
                .to_string();
            }
            let tmpl = tr3(
                "{name} respira fundo. A guerra ainda não acabou.",
                "{name} catches a breath. The war is not over yet.",
                "{name} respira hondo. La guerra aún no termina.",
            );
            tmpl.replace("{name}", name)
        }
    }
}

pub fn narrator_line(stage: usize) -> &'static str {
    let _ = stage;
    tr3(
        "A fogueira dura pouco. A escolha dura até a próxima luta.",
        "The campfire is brief. The choice lasts until the next fight.",
        "La hoguera dura poco. La elección dura hasta la próxima pelea.",
    )
}

pub fn apply(run: &mut StoryRun, boon: Boon) {
    match boon {
        Boon::Rest => {
            run.life = (run.life + 0.15).clamp(0.0, 1.0);
        }
        Boon::Sharpen => {
            run.score += 1500;
            run.life = (run.life + 0.05).clamp(0.0, 1.0);
        }
    }
    finish(run);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run() -> StoryRun {
        StoryRun::default()
    }

    #[test]
    fn campfire_starts_once_and_finishes() {
        let mut r = run();
        assert!(!pending(&r));
        start(&mut r);
        assert!(pending(&r));
        start(&mut r);
        assert_eq!(r.campfire, 1);
        finish(&mut r);
        assert!(!pending(&r));
        assert_eq!(r.campfire, DONE);
    }

    #[test]
    fn rest_recovers_more_life_than_sharpen() {
        let mut rest = run();
        rest.life = 0.4;
        apply(&mut rest, Boon::Rest);
        let mut sharp = run();
        sharp.life = 0.4;
        apply(&mut sharp, Boon::Sharpen);
        assert!(rest.life > sharp.life);
        assert_eq!(sharp.score, 1500);
        assert!(rest.score == 0);
    }

    #[test]
    fn hero_line_has_fallback_with_name() {
        let line = hero_line("umf:unknown", "Ryuji");
        assert!(line.contains("Ryuji"));
    }

    #[test]
    fn boon_round_trips() {
        assert!(matches!(Boon::from_u8(1), Some(Boon::Rest)));
        assert!(matches!(Boon::from_u8(2), Some(Boon::Sharpen)));
        assert!(Boon::from_u8(0).is_none());
    }
}
