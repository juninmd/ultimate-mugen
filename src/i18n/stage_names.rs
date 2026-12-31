use super::{get, Lang};

const NAMES: [(&str, &str, &str); 67] = [
    (
        "Telhado do Dojo — Pôr do Sol",
        "Dojo Rooftop — Sunset",
        "Tejado del Dojo — Atardecer",
    ),
    (
        "Neo-Metrópole 2099",
        "Neo-Metropolis 2099",
        "Neo-Metrópolis 2099",
    ),
    (
        "Bambuzal ao Luar",
        "Moonlit Bamboo Grove",
        "Bambú a la Luz de la Luna",
    ),
    ("Planalto Rochoso", "Rocky Plateau", "Meseta Rocosa"),
    (
        "Portão dos Espíritos",
        "Spirit Gate",
        "Puerta de los Espíritus",
    ),
    ("Cratera Vulcânica", "Volcanic Crater", "Cráter Volcánico"),
    (
        "Praça do Interior — Brasil",
        "Country Town Square — Brazil",
        "Plaza del Pueblo — Brasil",
    ),
    (
        "Grande Muralha da China",
        "Great Wall of China",
        "Gran Muralla China",
    ),
    (
        "Petra — Al-Khazneh",
        "Petra — Al-Khazneh",
        "Petra — Al-Khazneh",
    ),
    (
        "Cristo Redentor — Corcovado",
        "Christ the Redeemer — Corcovado",
        "Cristo Redentor — Corcovado",
    ),
    (
        "Cidade do Interior — Texas, EUA",
        "Small Town — Texas, USA",
        "Pueblo del Interior — Texas, EE. UU.",
    ),
    (
        "Chichén Itzá — Templo de Kukulcán",
        "Chichén Itzá — Temple of Kukulcán",
        "Chichén Itzá — Templo de Kukulcán",
    ),
    ("Coliseu de Roma", "Colosseum of Rome", "Coliseo de Roma"),
    (
        "Taj Mahal — Palácio de Mármore",
        "Taj Mahal — Marble Palace",
        "Taj Mahal — Palacio de Mármol",
    ),
    (
        "Pirâmides de Gizé",
        "Pyramids of Giza",
        "Pirámides de Guiza",
    ),
    (
        "Jardins Suspensos da Babilônia",
        "Hanging Gardens of Babylon",
        "Jardines Colgantes de Babilonia",
    ),
    (
        "Templo de Ártemis em Éfeso",
        "Temple of Artemis at Ephesus",
        "Templo de Artemisa en Éfeso",
    ),
    (
        "Estátua de Zeus em Olímpia",
        "Statue of Zeus at Olympia",
        "Estatua de Zeus en Olimpia",
    ),
    (
        "Mausoléu de Halicarnasso",
        "Mausoleum at Halicarnassus",
        "Mausoleo de Halicarnaso",
    ),
    ("Colosso de Rodes", "Colossus of Rhodes", "Coloso de Rodas"),
    (
        "Aeroporto 3D — Pôr do Sol",
        "3D Airport — Sunset",
        "Aeropuerto 3D — Atardecer",
    ),
    (
        "Farol de Alexandria — Pharos",
        "Lighthouse of Alexandria — Pharos",
        "Faro de Alejandría — Pharos",
    ),
    (
        "Paris — Cais do Sena",
        "Paris — Banks of the Seine",
        "París — Muelle del Sena",
    ),
    (
        "Salão do Eclipse — Lua Rubra",
        "Hall of the Eclipse — Red Moon",
        "Salón del Eclipse — Luna Roja",
    ),
    (
        "Salão do Eclipse — Sol Negro",
        "Hall of the Eclipse — Black Sun",
        "Salón del Eclipse — Sol Negro",
    ),
    (
        "Salão do Eclipse — Vazio Primordial",
        "Hall of the Eclipse — Primordial Void",
        "Salón del Eclipse — Vacío Primordial",
    ),
    ("Olho da Tormenta", "Eye of the Storm", "Ojo de la Tormenta"),
    ("Corte de Ferro", "Iron Court", "Corte de Hierro"),
    ("Trono em Queda", "Falling Throne", "Trono en Caída"),
    (
        "Olho das Mil Pétalas",
        "Eye of a Thousand Petals",
        "Ojo de los Mil Pétalos",
    ),
    (
        "Campo do Último Sino",
        "Field of the Last Bell",
        "Campo de la Última Campana",
    ),
    (
        "Jardim dos Espelhos",
        "Garden of Mirrors",
        "Jardín de los Espejos",
    ),
    ("Santuário Sem Lua", "Moonless Shrine", "Santuario Sin Luna"),
    ("Nevasca Eterna", "Endless Whiteout", "Ventisca Eterna"),
    ("Navio do Kraken", "Ship of the Kraken", "Barco del Kraken"),
    (
        "Coração do Vulcão",
        "Heart of the Volcano",
        "Corazón del Volcán",
    ),
    (
        "Portão das Cinzas",
        "Gate of Ashes",
        "Portal de las Cenizas",
    ),
    (
        "Trono da Estrela Rubra",
        "Throne of the Red Star",
        "Trono de la Estrella Roja",
    ),
    (
        "Templo do Lótus Carmesim",
        "Temple of the Crimson Lotus",
        "Templo del Loto Carmesí",
    ),
    (
        "Lótus Escarlate — Sombra Carmesim",
        "Scarlet Lotus — Crimson Shadow",
        "Loto Escarlata — Sombra Carmesí",
    ),
    (
        "Lótus Escarlate — Jardim Espectral",
        "Scarlet Lotus — Spectral Garden",
        "Loto Escarlata — Jardín Espectral",
    ),
    (
        "Coroa Glacial — Inverno Eterno",
        "Glacial Crown — Eternal Winter",
        "Corona Glacial — Invierno Eterno",
    ),
    (
        "Santuário da Lâmina de Gelo",
        "Sanctuary of the Frost Blade",
        "Santuario de la Hoja de Hielo",
    ),
    (
        "Convés da Tempestade Salgada",
        "Deck of the Salt Storm",
        "Cubierta de la Tormenta Salada",
    ),
    (
        "Santuário das Mil Pétalas",
        "Sanctuary of a Thousand Petals",
        "Santuario de los Mil Pétalos",
    ),
    (
        "Altar da Lua Negra",
        "Altar of the Black Moon",
        "Altar de la Luna Negra",
    ),
    (
        "Cais da Aurora (exemplo)",
        "Aurora Harbor (example)",
        "Puerto de la Aurora (ejemplo)",
    ),
    (
        "Lagoa Glacial — Aurora Boreal",
        "Glacial Lagoon — Aurora Borealis",
        "Laguna Glacial — Aurora Boreal",
    ),
    (
        "Arquipélago nas Nuvens",
        "Sky Archipelago",
        "Archipiélago en las Nubes",
    ),
    (
        "Atlântida Submersa",
        "Sunken Atlantis",
        "Atlántida Sumergida",
    ),
    (
        "Fundição a Vapor — Distrito das Engrenagens",
        "Steampunk Foundry — Gear District",
        "Fundición a Vapor — Distrito de los Engranajes",
    ),
    (
        "Vale Assombrado — Lua de Outono",
        "Haunted Hollow — Autumn Moon",
        "Valle Embrujado — Luna de Otoño",
    ),
    (
        "Estação Orbital — Cais Estelar",
        "Orbital Station — Star Dock",
        "Estación Orbital — Muelle Estelar",
    ),
    (
        "Ferro-Velho — Pátio das Sucatas",
        "Scrapyard — Iron Graveyard",
        "Desguace — Patio de Chatarra",
    ),
    (
        "Boteco da Esquina — Brasil",
        "Corner Bar — Brazil",
        "Bar de la Esquina — Brasil",
    ),
    (
        "Restaurante da Avenida — Noite",
        "Avenue Restaurant — Night",
        "Restaurante de la Avenida — Noche",
    ),
    (
        "Barbearia Clássica — Rua do Centro",
        "Classic Barbershop — Downtown",
        "Barbería Clásica — Calle del Centro",
    ),
    (
        "Estádio de Futebol — Arquibancada Lotada",
        "Football Stadium — Packed Stands",
        "Estadio de Fútbol — Gradas Llenas",
    ),
    (
        "I Casa — Templo das Cinzas",
        "House I — Temple of Ashes",
        "Casa I — Templo de las Cenizas",
    ),
    (
        "II Casa — Templo da Coroa Escarlate",
        "House II — Temple of the Scarlet Crown",
        "Casa II — Templo de la Corona Escarlata",
    ),
    (
        "III Casa — Templo dos Espelhos",
        "House III — Temple of Mirrors",
        "Casa III — Templo de los Espejos",
    ),
    (
        "IV Casa — Templo do Gelo Eterno",
        "House IV — Temple of Eternal Frost",
        "Casa IV — Templo del Hielo Eterno",
    ),
    (
        "V Casa — Templo da Lâmina Silenciosa",
        "House V — Temple of the Silent Blade",
        "Casa V — Templo de la Hoja Silenciosa",
    ),
    (
        "VI Casa — Templo da Tempestade",
        "House VI — Temple of the Tempest",
        "Casa VI — Templo de la Tempestad",
    ),
    (
        "VII Casa — Templo das Mil Pétalas",
        "House VII — Temple of a Thousand Petals",
        "Casa VII — Templo de los Mil Pétalos",
    ),
    (
        "VIII Casa — Templo da Lua Negra",
        "House VIII — Temple of the Black Moon",
        "Casa VIII — Templo de la Luna Negra",
    ),
    (
        "Casa Suprema — Santuário do Eclipse",
        "Supreme House — Sanctuary of the Eclipse",
        "Casa Suprema — Santuario del Eclipse",
    ),
];

pub fn shown(name: &str) -> &str {
    let lang = get();
    match NAMES.iter().find(|(pt, _, _)| *pt == name) {
        Some((_, en, _)) if lang == Lang::En => en,
        Some((_, _, es)) if lang == Lang::Es => es,
        _ => name,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_builtin_stage_name_has_a_translation() {
        for stage in crate::stage_data::builtin_all()
            .iter()
            .filter(|s| !s.id.starts_with("mugen"))
        {
            assert!(
                NAMES.iter().any(|(pt, _, _)| *pt == stage.name),
                "missing translation for {}",
                stage.name
            );
        }
        for arena in crate::stages::finale::ARENAS {
            assert!(
                NAMES.iter().any(|(pt, _, _)| *pt == arena.name),
                "missing translation for {}",
                arena.name
            );
        }
    }

    #[test]
    fn every_translation_entry_has_all_three_languages() {
        for (pt, en, es) in NAMES {
            assert!(
                !pt.trim().is_empty() && !en.trim().is_empty() && !es.trim().is_empty(),
                "{pt}"
            );
        }
    }
}
