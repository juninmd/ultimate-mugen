use super::*;
use crate::i18n::{fill, tr3};

const METER: f32 = 0.34;
const CANCEL_W: f32 = 110.0;
const CANCEL_H: f32 = 22.0;
const GAP: f32 = 12.0;

struct Slots {
    meter: Rect,
    line: Rect,
    cancel: Rect,
}

fn slots(x: f32, y: f32, w: f32) -> Slots {
    let meter = Rect::new(x, y, w * METER, 14.0);
    let cancel = Rect::new(x + w - CANCEL_W, y - 4.0, CANCEL_W, CANCEL_H);
    let left = meter.x + meter.w + GAP;
    Slots {
        meter,
        line: Rect::new(left, y - 4.0, cancel.x - GAP - left, CANCEL_H),
        cancel,
    }
}

impl App {
    pub(super) fn market_download_bar(&self, x: f32, y: f32, w: f32, acts: &mut Vec<Act>) {
        let Slots {
            meter,
            line,
            cancel,
        } = slots(x, y, w);
        let p = &self.market.progress;
        let (done, total) = if p.total_bytes > 0 {
            (p.done_bytes as f32, p.total_bytes as f32)
        } else {
            (p.done_files as f32, p.total_files.max(1) as f32)
        };
        self.ui
            .adapted_meter(meter.x, meter.y, meter.w, done / total);
        let waiting = self.market.queue.len();
        let queue = if waiting > 0 {
            format!(" · {waiting} {}", tr3("na fila", "queued", "en cola"))
        } else {
            String::new()
        };
        let text = fill(
            tr3(
                "Baixando {name} · {done}/{total} arquivos · {bytes}{queue}",
                "Downloading {name} · {done}/{total} files · {bytes}{queue}",
                "Descargando {name} · {done}/{total} archivos · {bytes}{queue}",
            ),
            &[
                ("name", &self.market.current_name().unwrap_or_default()),
                ("done", &p.done_files.to_string()),
                ("total", &p.total_files.to_string()),
                ("bytes", &fmt_bytes(p.done_bytes)),
                ("queue", &queue),
            ],
        );
        self.ui.text(
            &self.fit_line(&text, 16.0, line.w),
            line.x,
            line.y + 16.0,
            16.0,
            WHITE,
            Align::Left,
            false,
        );
        self.ui.adapted_plate(
            cancel.x,
            cancel.y,
            cancel.w,
            cancel.h,
            Some(alpha(hex("#ff4d6d"), 0.8)),
        );
        self.ui.text(
            mt("Cancelar"),
            cancel.x + cancel.w / 2.0,
            cancel.y + 16.0,
            14.0,
            WHITE,
            Align::Center,
            true,
        );
        if self.clicked_rect(cancel.x, cancel.y, cancel.w, cancel.h) {
            acts.push(Act::StopDownloads);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancelling_a_download_never_lands_on_the_remove_button() {
        let Slots {
            meter,
            line,
            cancel,
        } = slots(390.0, 604.0, 850.0);
        assert!(cancel.y + cancel.h <= actions::ROW_A);
        assert!(line.y + line.h <= actions::ROW_A);
        assert!(meter.x + meter.w < line.x && line.x + line.w < cancel.x);
        assert!(line.w > 300.0);
    }
}
