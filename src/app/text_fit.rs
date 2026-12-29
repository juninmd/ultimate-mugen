use super::*;

fn clipped(text: &str, room: f32, wide: impl Fn(&str) -> f32) -> String {
    let mut used = 0.0;
    let mut keep = 0;
    for (at, letter) in text.char_indices() {
        let end = at + letter.len_utf8();
        used += wide(&text[at..end]);
        if used > room {
            break;
        }
        if !letter.is_whitespace() {
            keep = end;
        }
    }
    format!("{}…", &text[..keep])
}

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
        let wide = |part: &str| self.ui.measure(part, size, bold);
        clipped(text, max_w - wide("…"), wide)
    }

    pub(crate) fn fit_size(&self, text: &str, max: f32, min: f32, max_w: f32) -> f32 {
        let mut size = (max * max_w / self.ui.measure(text, max, true).max(1.0)).clamp(min, max);
        while size > min && self.ui.measure(text, size, true) > max_w {
            size -= 0.5;
        }
        size
    }
}

#[cfg(test)]
mod tests {
    use super::clipped;

    fn width(text: &str) -> f32 {
        text.chars().count() as f32
    }

    #[test]
    fn a_long_name_keeps_every_letter_that_fits() {
        assert_eq!(clipped("ABCDEF", 4.0, width), "ABCD…");
        assert_eq!(clipped("AÇÃO", 3.0, width), "AÇÃ…");
    }

    #[test]
    fn the_cut_never_leaves_a_space_before_the_dots() {
        assert_eq!(clipped("THE END", 4.0, width), "THE…");
        assert_eq!(clipped("ABC", 0.0, width), "…");
    }
}
