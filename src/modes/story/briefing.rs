use super::{Phase, StoryRun};
use crate::i18n::tr3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Approach {
    Blitz,
    Fortify,
    Sabotage,
}

impl Approach {
    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            1 => Some(Self::Blitz),
            2 => Some(Self::Fortify),
            3 => Some(Self::Sabotage),
            _ => None,
        }
    }

    pub fn key(self) -> u8 {
        match self {
            Self::Blitz => 1,
            Self::Fortify => 2,
            Self::Sabotage => 3,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Blitz => tr3("INVESTIDA", "BLITZ", "EMBESTIDA"),
            Self::Fortify => tr3("FORTIFICAR", "FORTIFY", "FORTIFICAR"),
            Self::Sabotage => tr3("SABOTAGEM", "SABOTAGE", "SABOTAJE"),
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            Self::Blitz => tr3(
                "Mais pontos no ataque, mas sem rede de segurança.",
                "More score on attack, but no safety net.",
                "Más puntos al ataque, pero sin red de seguridad.",
            ),
            Self::Fortify => tr3(
                "Recupera vida antes de entrar na fase.",
                "Recover life before entering the stage.",
                "Recupera vida antes de entrar en la fase.",
            ),
            Self::Sabotage => tr3(
                "Bônus de pontos e uma vantagem suja no próximo chefe.",
                "Score bonus and a dirty edge on the next boss.",
                "Bono de puntos y una ventaja sucia en el próximo jefe.",
            ),
        }
    }
}

pub const PAGES: u8 = 2;

pub fn pending(run: &StoryRun) -> bool {
    run.phase == Phase::Intro && run.briefing < PAGES && !super::prefight::pending(run)
}

pub fn choosing(run: &StoryRun) -> bool {
    run.phase == Phase::Intro && run.briefing + 1 == PAGES && !super::prefight::pending(run)
}

pub fn line(stage: usize, page: usize) -> &'static str {
    match (stage, page) {
        (0, 0) => tr3(
            "Os becos estão tomados. A gangue marcou território e cobra pedágio de medo.",
            "The alleys are taken. The gang marked territory and charges a toll in fear.",
            "Los callejones están tomados. La banda marcó territorio y cobra peaje en miedo.",
        ),
        (0, _) => tr3(
            "Como você vai entrar: atropelando, se protegendo ou jogando sujo?",
            "How do you go in: charging through, guarding up, or playing dirty?",
            "¿Cómo vas a entrar: arrollando, protegiéndote o jugando sucio?",
        ),
        (1, 0) => tr3(
            "O metrô virou rota de fuga. Se eles cruzarem os trilhos, somem na cidade.",
            "The subway became an escape route. If they cross the tracks, they vanish into the city.",
            "El metro se volvió ruta de escape. Si cruzan las vías, desaparecen en la ciudad.",
        ),
        (1, _) => tr3(
            "Escolha o seu plano antes que o próximo trem passe.",
            "Choose your plan before the next train passes.",
            "Elige tu plan antes de que pase el próximo tren.",
        ),
        (2, 0) => tr3(
            "O bambuzal esconde olhos em todo lugar. Um passo errado e vira emboscada.",
            "The bamboo grove hides eyes everywhere. One wrong step becomes an ambush.",
            "El bambuzal esconde ojos por todas partes. Un paso en falso y es una emboscada.",
        ),
        (2, _) => tr3(
            "Velocidade, cautela ou truque. O bambu não perdoa indecisão.",
            "Speed, caution, or trickery. Bamboo forgives no hesitation.",
            "Velocidad, cautela o truco. El bambú no perdona la indecisión.",
        ),
        (3, 0) => tr3(
            "A área industrial é do chefe. Aço, fumaça e gente paga para te parar.",
            "The industrial zone belongs to the boss. Steel, smoke, and people paid to stop you.",
            "La zona industrial es del jefe. Acero, humo y gente pagada para detenerte.",
        ),
        (3, _) => tr3(
            "Você pode bater forte, aguentar firme ou sabotar a máquina.",
            "You can hit hard, hold firm, or sabotage the machine.",
            "Puedes golpear fuerte, aguantar firme o sabotear la máquina.",
        ),
        (_, 0) => tr3(
            "A cobertura. O chefão está lá em cima esperando você cometer um erro.",
            "The rooftop. The kingpin is up there waiting for you to make a mistake.",
            "La azotea. El jefe está allá arriba esperando que cometas un error.",
        ),
        (_, _) => tr3(
            "Última escolha antes do fim. Como você sobe essas escadas?",
            "Last choice before the end. How do you climb those stairs?",
            "Última elección antes del final. ¿Cómo subes esas escaleras?",
        ),
    }
}

pub fn apply(run: &mut StoryRun, approach: Approach) {
    run.approach = approach.key();
    match approach {
        Approach::Blitz => {
            run.score += 750 * (run.stage as i64 + 1);
        }
        Approach::Fortify => {
            run.life = (run.life + 0.18).clamp(0.0, 1.0);
        }
        Approach::Sabotage => {
            run.score += 500 * (run.stage as i64 + 1);
            run.bonus = true;
        }
    }
}

pub fn chosen(run: &StoryRun) -> Option<Approach> {
    Approach::from_u8(run.approach)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_stage_has_two_briefing_lines() {
        for stage in 0..5 {
            let a = line(stage, 0);
            let b = line(stage, 1);
            assert!(!a.is_empty());
            assert!(!b.is_empty());
            assert_ne!(a, b);
        }
    }

    #[test]
    fn approach_round_trips_and_labels_exist() {
        for v in 1..=3 {
            let a = Approach::from_u8(v).unwrap();
            assert_eq!(a.key(), v);
            assert!(!a.label().is_empty());
            assert!(!a.hint().is_empty());
        }
        assert_eq!(Approach::from_u8(0), None);
    }

    #[test]
    fn apply_changes_run_state() {
        let mut run = StoryRun::default();
        apply(&mut run, Approach::Fortify);
        assert_eq!(run.approach, 2);
        assert!(run.life > 1.0 - 0.01); // was 1.0, clamped

        let mut run = StoryRun {
            stage: 2,
            life: 0.5,
            score: 0,
            ..StoryRun::default()
        };
        apply(&mut run, Approach::Blitz);
        assert_eq!(run.approach, 1);
        assert_eq!(run.score, 2250);

        let mut run = StoryRun {
            stage: 1,
            score: 100,
            ..StoryRun::default()
        };
        apply(&mut run, Approach::Sabotage);
        assert_eq!(run.approach, 3);
        assert!(run.bonus);
        assert_eq!(run.score, 1100);
    }

    #[test]
    fn pending_only_on_intro_before_choice() {
        let mut run = StoryRun::default();
        assert!(pending(&run));
        run.briefing = PAGES;
        assert!(!pending(&run));
        run.briefing = 0;
        run.phase = Phase::Cleared;
        assert!(!pending(&run));
    }
}
