const MIN_W: f32 = 40.0;
const PAD: f32 = 20.0;
const SPAN: f32 = 556.0;

pub(super) fn filter_widths(text: &[f32], gap: f32) -> Vec<f32> {
    let mut widths: Vec<f32> = text.iter().map(|t| (t + PAD).max(MIN_W)).collect();
    let room = SPAN - gap * widths.len().saturating_sub(1) as f32;
    let sum: f32 = widths.iter().sum();
    if sum > room {
        widths.iter_mut().for_each(|w| *w *= room / sum);
    }
    widths
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_labels_keep_their_natural_width() {
        let w = filter_widths(&[20.0, 30.0], 4.0);
        assert_eq!(w, vec![40.0, 50.0]);
    }

    #[test]
    fn long_labels_never_overflow_the_span() {
        let w = filter_widths(&[90.0; 7], 4.0);
        let total = w.iter().sum::<f32>() + 4.0 * 6.0;
        assert!(total <= SPAN + 0.01, "{total}");
    }

    #[test]
    fn longer_label_gets_more_room_than_a_short_one() {
        let w = filter_widths(&[20.0, 70.0, 70.0, 70.0, 70.0, 70.0, 70.0], 4.0);
        assert!(w[1] > w[0]);
    }
}
