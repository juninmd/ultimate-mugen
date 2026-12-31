use super::{m, StageMeta};

pub(super) const META_C: [StageMeta; 5] = [
    m(
        "junkyard",
        [
            "Pátio de sucatas e aço sob o pôr do sol",
            "Scrapyard of steel under the sunset",
            "Desguace de acero bajo el atardecer",
        ],
        ["Terra", "Earth", "Tierra"],
        6,
    ),
    m(
        "street_bar",
        [
            "Boteco iluminado em noite quente de bairro",
            "Warm neighborhood corner bar at twilight",
            "Bar de esquina iluminado al anochecer",
        ],
        ["Fogo", "Fire", "Fuego"],
        6,
    ),
    m(
        "street_restaurant",
        [
            "Fachada iluminada na avenida noturna",
            "Glowing bistro facade on a night avenue",
            "Fachada iluminada en la avenida nocturna",
        ],
        ["Luz", "Light", "Luz"],
        32,
    ),
    m(
        "barbershop",
        [
            "Barbearia clássica sob o céu de fim de tarde",
            "Classic downtown barbershop at golden hour",
            "Barbería clásica bajo el cielo del atardecer",
        ],
        ["Vento", "Wind", "Viento"],
        10,
    ),
    m(
        "football_pitch",
        [
            "Gramado vibrante sob refletores e torcida lotada",
            "Vibrant pitch under stadium floodlights and roaring fans",
            "Césped vibrante bajo reflectores y gradas llenas",
        ],
        ["Vento", "Wind", "Viento"],
        6,
    ),
];
