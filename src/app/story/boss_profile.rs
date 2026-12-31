use crate::app::App;
use crate::comic::{CREAM, INK};
use crate::gfx::*;
use crate::poly;
use crate::story::StoryRun;
use crate::ui::*;

const X: f32 = 44.0;
const NAME_Y: f32 = 524.0;
const NATIONALITY_Y: f32 = 550.0;
const BIO_Y: f32 = 574.0;
const BIO_LINE: f32 = 17.0;
const BIO_SIZE: f32 = 14.0;
const BIO_WIDTH: f32 = 330.0;
const BIO_LINES: usize = 4;
const FLAG_W: f32 = 24.0;

pub(crate) fn stage_boss(run: &StoryRun, player: &str) -> &'static str {
    run.stage_boss_id(player)
}

impl App {
    pub(crate) fn draw_story_boss_profile(&self, boss: usize, reveal: f32) {
        let entry = &self.reg.chars[boss];
        let Some(profile) = crate::profile::of(entry) else {
            return;
        };
        let lang = crate::profile::lang();
        let plate = [(28.0, 492.0), (396.0, 492.0), (430.0, 646.0), (28.0, 646.0)]
            .map(|(x, y)| vec2(self.ui.x(x), self.ui.y(y)));
        poly::solid(&plate, alpha(INK, 0.86 * reveal));
        let title = crate::i18n::tr3("CHEFE", "BOSS", "JEFE");
        let name = format!("{title} · {}", entry.name.to_uppercase());
        let size = self.fit_size(&name, 24.0, 15.0, BIO_WIDTH);
        self.ui.text(
            &name,
            X,
            NAME_Y,
            size,
            alpha(CREAM, reveal),
            Align::Left,
            true,
        );
        let nationality = format!(
            "{}: {}",
            crate::profile::nationality_label(),
            profile.nationality.pick(lang)
        )
        .to_uppercase();
        self.ui
            .flag(&profile.country, X, NATIONALITY_Y - 14.0, FLAG_W, reveal);
        self.ui.text(
            &nationality,
            X + FLAG_W + 8.0,
            NATIONALITY_Y,
            13.0,
            alpha(WHITE, 0.8 * reveal),
            Align::Left,
            true,
        );
        let lines = crate::profile::wrap(profile.bio.pick(lang), BIO_WIDTH, |s| {
            self.ui.measure(s, BIO_SIZE, false)
        });
        for (n, line) in lines.iter().take(BIO_LINES).enumerate() {
            let y = BIO_Y + n as f32 * BIO_LINE;
            self.ui.text(
                line,
                X,
                y,
                BIO_SIZE,
                alpha(WHITE, 0.92 * reveal),
                Align::Left,
                false,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stage_boss_swaps_when_the_player_picked_it() {
        let run = StoryRun::default();
        let def = run.stage_def();
        assert_eq!(stage_boss(&run, "kaito"), def.boss);
        assert_eq!(stage_boss(&run, def.boss), def.alt_boss);
    }
}
