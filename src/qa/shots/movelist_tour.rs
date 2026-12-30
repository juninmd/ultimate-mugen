use super::{screen, stage};
use crate::app::{App, Mode};

pub(super) fn import(app: &mut App) {
    for path in std::env::var("UME_ROSTER_ZIPS")
        .unwrap_or_default()
        .split(':')
        .filter(|p| !p.is_empty())
    {
        let bytes = std::fs::read(path).unwrap_or_else(|error| panic!("{path}: {error}"));
        app.reg
            .import_zip(&bytes)
            .unwrap_or_else(|error| panic!("{path}: {error}"));
    }
}

fn hero_idx(app: &App, wanted: &str) -> usize {
    let wanted = wanted.to_lowercase();
    app.reg
        .chars
        .iter()
        .position(|c| c.id.to_lowercase().contains(&wanted))
        .unwrap_or_else(|| {
            panic!(
                "no fighter id contains `{wanted}`: {:?}",
                app.reg.chars.iter().map(|c| &c.id).collect::<Vec<_>>()
            )
        })
}

fn pick(app: &App, wanted: &str) -> Option<usize> {
    let moves = &app.session.as_ref()?.m.fighters[0].def.movelist;
    moves
        .iter()
        .position(|mv| {
            mv.command.eq_ignore_ascii_case(wanted) || mv.name.eq_ignore_ascii_case(wanted)
        })
        .or_else(|| {
            moves
                .iter()
                .position(|mv| mv.name.to_lowercase().contains(&wanted.to_lowercase()))
        })
}

pub(crate) async fn run(app: &mut App, dir: &str) {
    import(app);
    let rival = std::env::var("UME_RIVAL").unwrap_or_else(|_| "kaito".into());
    let arena = std::env::var("UME_STAGE").unwrap_or_else(|_| "dojo".into());
    let heroes: Vec<String> = std::env::var("UME_CHARS")
        .unwrap_or_else(|_| "lian".into())
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    for hero in heroes {
        app.mode = Mode::Watch;
        app.sel = (
            hero_idx(app, &hero),
            hero_idx(app, &rival),
            stage(app, &arena),
        );
        app.start_fight().await;
        app.session.as_mut().unwrap().paused = true;
        let id = app.session.as_ref().unwrap().m.fighters[0].def.id.clone();
        let slug: String = id
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect();
        app.pause_preview(1, 0, &[]);
        screen(app, dir, &format!("movelist-{slug}-top"), 30).await;
        if std::env::var("UME_MOVELIST_ACCORDION").is_ok() {
            app.pause_set_ai(true, false);
            screen(app, dir, &format!("movelist-{slug}-ai-closed"), 40).await;
            app.pause_set_ai(true, true);
            screen(app, dir, &format!("movelist-{slug}-ai-open"), 50).await;
            app.pause_set_ai(false, false);
        }
        let picks = std::env::var("UME_MOVELIST_PICKS")
            .unwrap_or_else(|_| "SPECIAL 7,SPECIAL 11,SPECIAL 3".into());
        for wanted in picks.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()) {
            let Some(idx) = pick(app, wanted) else {
                continue;
            };
            let label: String = wanted
                .chars()
                .map(|c| {
                    if c.is_ascii_alphanumeric() {
                        c.to_ascii_lowercase()
                    } else {
                        '-'
                    }
                })
                .collect();
            app.pause_preview(1, idx, &[]);
            screen(app, dir, &format!("movelist-{slug}-{label}"), 35).await;
        }
        let total = app.session.as_ref().unwrap().m.fighters[0]
            .def
            .movelist
            .len();
        if total > 0 {
            app.pause_preview(1, total - 1, &[]);
            screen(app, dir, &format!("movelist-{slug}-end"), 35).await;
        }
    }
}
