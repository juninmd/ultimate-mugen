use super::*;

impl App {
    pub(crate) fn fit_label(&self, text: &str, size: f32, max_w: f32) -> String {
        self.fit_text(text, size, max_w, true)
    }

    pub(crate) fn fit_line(&self, text: &str, size: f32, max_w: f32) -> String {
        self.fit_text(text, size, max_w, false)
    }

    fn fit_text(&self, text: &str, size: f32, max_w: f32, bold: bool) -> String {
        if self.ui.measure(text, size, bold) <= max_w {
            return text.to_string();
        }
        let mut kept: Vec<char> = text.chars().collect();
        while !kept.is_empty() {
            kept.pop();
            let candidate = format!("{}…", kept.iter().collect::<String>().trim_end());
            if self.ui.measure(&candidate, size, bold) <= max_w {
                return candidate;
            }
        }
        "…".to_string()
    }

    pub(crate) fn fit_size(&self, text: &str, max: f32, min: f32, max_w: f32) -> f32 {
        let mut size = (max * max_w / self.ui.measure(text, max, true).max(1.0)).clamp(min, max);
        while size > min && self.ui.measure(text, size, true) > max_w {
            size -= 0.5;
        }
        size
    }
}
