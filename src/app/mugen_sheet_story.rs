use super::*;
use crate::i18n::tr3;
use crate::registry::Src;

const STORY_X: f32 = 410.0;
const STORY_W: f32 = 830.0;
const STORY_Y: f32 = 376.0;
const ROW: f32 = 18.0;
const LABEL_W: f32 = 76.0;
const LIST_Y: f32 = 400.0;
const LIST_GAP: f32 = 34.0;

impl App {
    fn known_names(&self, nc: &ume_native::NativeChar) -> String {
        let name = |id: &str| {
            self.reg
                .chars
                .iter()
                .find(|e| {
                    e.id.strip_prefix("umf:")
                        .unwrap_or(&e.id)
                        .eq_ignore_ascii_case(id)
                })
                .map(|e| e.name.clone())
        };
        nc.rivals
            .iter()
            .filter_map(|(id, rival)| {
                Some(format!(
                    "{} ({})",
                    name(id)?,
                    super::vs_bond::label(rival.kind.unwrap_or_default())
                        .0
                        .to_lowercase()
                ))
            })
            .collect::<Vec<_>>()
            .join(", ")
    }
    pub(super) fn sheet_story(&self, i: usize) -> f32 {
        let Src::Native(nc) = &self.reg.chars[i].src else {
            return LIST_Y;
        };
        let forms = nc
            .abilities
            .iter()
            .flat_map(|a| &a.forms)
            .map(|f| crate::i18n::fighter_lines::shown(&f.name).to_string())
            .collect::<Vec<_>>()
            .join(" > ");
        let motive = nc
            .profile
            .as_ref()
            .map(|p| p.motive.pick(crate::profile::lang()).to_string())
            .unwrap_or_default();
        let rows = [
            (tr3("Formas", "Forms", "Formas"), forms, 1),
            (tr3("Motivo", "Motive", "Motivo"), motive, 2),
            (
                tr3("Relações", "Knows", "Relaciones"),
                self.known_names(nc),
                2,
            ),
        ];
        let mut y = STORY_Y;
        for (label, value, most) in rows.into_iter().filter(|row| !row.1.is_empty()) {
            self.ui
                .text(label, STORY_X, y, 14.0, hex("#8a8fa6"), Align::Left, true);
            let lines = crate::profile::wrap(&value, STORY_W - LABEL_W, |s| {
                self.ui.measure(s, 14.0, false)
            });
            for line in lines.iter().take(most) {
                self.ui
                    .text(line, STORY_X + LABEL_W, y, 14.0, WHITE, Align::Left, false);
                y += ROW;
            }
        }
        if y == STORY_Y {
            LIST_Y
        } else {
            y + LIST_GAP - ROW + 10.0
        }
    }
}
