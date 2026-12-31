mod store;
pub use store::{load_best_ms, save_best_ms};

pub fn format_ms(ms: u64) -> String {
    let total = ms / 1000;
    let mins = total / 60;
    let secs = total % 60;
    let tenths = (ms % 1000) / 100;
    format!("{mins}:{secs:02}.{tenths}")
}

pub fn ticks_to_ms(ticks: i64) -> u64 {
    (ticks.max(0) as u64) * 1000 / 60
}

pub fn is_new_record(elapsed_ms: u64, best_ms: Option<u64>) -> bool {
    best_ms.is_none_or(|best| elapsed_ms < best)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_time_as_minutes_seconds_tenths() {
        assert_eq!(format_ms(0), "0:00.0");
        assert_eq!(format_ms(9_900), "0:09.9");
        assert_eq!(format_ms(61_234), "1:01.2");
    }

    #[test]
    fn ticks_convert_to_milliseconds() {
        assert_eq!(ticks_to_ms(0), 0);
        assert_eq!(ticks_to_ms(60), 1000);
        assert_eq!(ticks_to_ms(90), 1500);
        assert_eq!(ticks_to_ms(-5), 0);
    }

    #[test]
    fn new_record_when_none_or_faster() {
        assert!(is_new_record(3_000, None));
        assert!(is_new_record(2_999, Some(3_000)));
        assert!(!is_new_record(3_000, Some(3_000)));
        assert!(!is_new_record(3_500, Some(3_000)));
    }
}
