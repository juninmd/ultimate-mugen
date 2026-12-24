use crate::i18n::tr3;
use ume_arena3d::Call;
use ume_arena3d_view::{Banner, Hero, Mode, Sfx};

pub fn sound(sfx: Sfx) -> &'static str {
    match sfx {
        Sfx::Swing => "swing",
        Sfx::Heavy | Sfx::Wave => "swingh",
        Sfx::Charge => "super",
        Sfx::Hit => "hit",
        Sfx::Crush => "hitheavy",
        Sfx::Block => "guard",
        Sfx::Parry => "counter",
        Sfx::Crash => "guardbreak",
        Sfx::Vanish => "burst",
        Sfx::Dodge => "dash",
        Sfx::Jump => "jump",
        Sfx::Land => "land",
        Sfx::Denied => "error",
    }
}

pub fn call(call: Call) -> (String, f32, &'static str) {
    match call {
        Call::Round(n) => (format!("Round {n}"), 1.4, "round"),
        Call::Fight => (tr3("Lutem", "Fight", "Luchen").into(), 0.8, "fight"),
        Call::Ko => (tr3("Nocaute", "Knockout", "Nocaut").into(), 1.6, "ko"),
        Call::Time => (tr3("Tempo", "Time", "Tiempo").into(), 1.6, "ko"),
    }
}

pub fn banner(banner: Banner, heroes: [Hero; 2]) -> (&'static str, f32) {
    match banner {
        Banner::Special(id) => (special(heroes[id]), 1.5),
        Banner::Behind => (tr3("Pelas costas", "From behind", "Por la espalda"), 0.8),
        Banner::PerfectGuard => (tr3("Defesa perfeita", "Perfect guard", "Defensa perfecta"), 0.9),
        Banner::GuardBroken => (tr3("Guarda quebrada", "Guard broken", "Guardia rota"), 1.0),
        Banner::PerfectDodge => (tr3("Esquiva perfeita", "Perfect dodge", "Esquiva perfecta"), 0.8),
        Banner::NoEnergy => (tr3("Sem energia", "Not enough energy", "Sin energía"), 0.6),
    }
}

pub fn special(hero: Hero) -> &'static str {
    match hero {
        Hero::Alvor => tr3("Maré Rompente", "Breaking Tide", "Marea Rompiente"),
        Hero::Vespera => tr3("Brasa Final", "Last Ember", "Brasa Final"),
    }
}

pub fn title(hero: Hero) -> &'static str {
    match hero {
        Hero::Alvor => tr3("Autômato da primeira maré", "Automaton of the first tide", "Autómata de la primera marea"),
        Hero::Vespera => tr3("Autômata do último sol", "Automaton of the last sun", "Autómata del último sol"),
    }
}

pub fn camera(mode: Mode) -> &'static str {
    match mode {
        Mode::Behind => tr3("Câmera atrás do lutador", "Camera behind the fighter", "Cámara detrás del luchador"),
        Mode::Side => tr3("Câmera lateral", "Side camera", "Cámara lateral"),
    }
}
