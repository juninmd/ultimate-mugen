use super::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum AccessAct {
    Colorblind,
    ReduceFlash,
    ReduceShake,
    ReduceMotion,
    HudScale,
    HudOpacity,
    MoveCallouts,
    TechniqueScenes,
}

const HUD_SCALES: [f32; 5] = [0.8, 0.9, 1.0, 1.1, 1.25];
const HUD_OPACITIES: [f32; 5] = [0.3, 0.5, 0.7, 0.85, 1.0];

fn nearest(steps: &[f32], value: f32) -> usize {
    steps
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| (*a - value).abs().total_cmp(&(*b - value).abs()))
        .map_or(0, |(index, _)| index)
}

impl App {
    pub(super) fn accessibility_rows(&self) -> Vec<Row> {
        let s = &self.settings;
        let t = crate::tweaks::current();
        vec![
            row(
                Act::Impact,
                tr3("Efeitos de impacto", "Impact effects", "Efectos de impacto"),
                crate::settings_labels::impact_level(s.impact),
                tr3(
                    "Tremor, zoom e flashes juntos · Mínimo desliga tudo",
                    "Shake, zoom and flashes together · Minimum turns them off",
                    "Temblor, zoom y destellos juntos · Mínimo apaga todo",
                ),
            ),
            row(
                Act::Access(AccessAct::Colorblind),
                tr3(
                    "Cores para daltonismo",
                    "Colour-blind colours",
                    "Colores para daltonismo",
                ),
                on_off(t.colorblind),
                tr3(
                    "Azul e laranja distinguíveis nas barras dos lados",
                    "Distinguishable blue and orange side bars",
                    "Azul y naranja distinguibles en las barras",
                ),
            ),
            row(
                Act::Access(AccessAct::ReduceFlash),
                tr3("Reduzir flashes", "Reduce flashes", "Reducir destellos"),
                on_off(t.reduce_flash),
                tr3(
                    "Sem flash de tela, inversão de cor ou brilho de impacto",
                    "No screen flash, colour inversion or hit glow",
                    "Sin destello de pantalla, inversión de color ni brillo",
                ),
            ),
            row(
                Act::Access(AccessAct::ReduceShake),
                tr3("Reduzir tremor", "Reduce shake", "Reducir temblor"),
                on_off(t.reduce_shake),
                tr3(
                    "Sem tremor de câmera nos impactos",
                    "No camera shake on impacts",
                    "Sin temblor de cámara en los impactos",
                ),
            ),
            row(
                Act::Access(AccessAct::ReduceMotion),
                tr3("Reduzir movimento", "Reduce motion", "Reducir movimiento"),
                on_off(t.reduce_motion),
                tr3(
                    "Tudo acima, mais zoom de câmera e animações de menu",
                    "All of the above, plus camera zoom and menu motion",
                    "Todo lo anterior, más zoom de cámara y menús",
                ),
            ),
            row(
                Act::Access(AccessAct::HudScale),
                tr3("Tamanho do HUD", "HUD size", "Tamaño del HUD"),
                format!("{:.0}%", t.hud_scale * 100.0),
                tr3(
                    "Escala barras, textos e painéis da luta",
                    "Scales fight bars, text and panels",
                    "Escala barras, textos y paneles del combate",
                ),
            ),
            row(
                Act::Access(AccessAct::HudOpacity),
                tr3("Opacidade do HUD", "HUD opacity", "Opacidad del HUD"),
                format!("{:.0}%", t.hud_opacity * 100.0),
                tr3(
                    "Mais transparente para ver mais da luta",
                    "More transparent to see more of the fight",
                    "Más transparente para ver más del combate",
                ),
            ),
            row(
                Act::Access(AccessAct::MoveCallouts),
                tr3("Anúncio de golpes", "Move callouts", "Aviso de golpes"),
                on_off(t.move_callouts),
                tr3(
                    "Faixa com o nome do especial ou super quando o golpe começa",
                    "Banner with the special or super name when the move starts",
                    "Franja con el nombre del especial o súper al iniciar el golpe",
                ),
            ),
            row(
                Act::Access(AccessAct::TechniqueScenes),
                tr3("Cenas de técnica", "Technique scenes", "Escenas de técnica"),
                on_off(t.technique_scenes),
                tr3(
                    "Animação em tela cheia nas técnicas famosas e transformações · 1v1",
                    "Full-screen animation on famous techniques and transformations · 1v1",
                    "Animación a pantalla completa en técnicas famosas y transformaciones · 1v1",
                ),
            ),
        ]
    }

    pub(super) fn accessibility_adjust(&mut self, act: AccessAct, step: i32) -> bool {
        let t = crate::tweaks::current();
        let (key, value) = match act {
            AccessAct::Colorblind => ("colorblind", (!t.colorblind).to_string()),
            AccessAct::ReduceFlash => ("reduce_flash", (!t.reduce_flash).to_string()),
            AccessAct::ReduceShake => ("reduce_shake", (!t.reduce_shake).to_string()),
            AccessAct::ReduceMotion => ("reduce_motion", (!t.reduce_motion).to_string()),
            AccessAct::HudScale => {
                let next =
                    HUD_SCALES[cycle(nearest(&HUD_SCALES, t.hud_scale), step, HUD_SCALES.len())];
                ("hud_scale", format!("{next}"))
            }
            AccessAct::HudOpacity => {
                let next = HUD_OPACITIES[cycle(
                    nearest(&HUD_OPACITIES, t.hud_opacity),
                    step,
                    HUD_OPACITIES.len(),
                )];
                ("hud_opacity", format!("{next}"))
            }
            AccessAct::MoveCallouts => ("move_callouts", (!t.move_callouts).to_string()),
            AccessAct::TechniqueScenes => ("technique_scenes", (!t.technique_scenes).to_string()),
        };
        crate::tweaks::set_accessibility(key, &value);
        true
    }
}
