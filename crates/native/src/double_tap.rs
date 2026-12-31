use super::types::NativeMove;
use std::borrow::Cow;

pub(super) fn command_of(m: &NativeMove) -> Cow<'_, str> {
    match m
        .input
        .split_once(',')
        .map(|(first, second)| (first.trim(), second.trim()))
    {
        Some((first, second)) if m.kind == "movement" && first == second => {
            Cow::Owned(format!("{first}, >~{first}, >{first}"))
        }
        _ => Cow::Borrowed(m.input.as_str()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use ume_engine::commands::{match_command, parse_command};
    use ume_engine::input::{k, InputHistory};

    const DOWN_FORWARD: u32 = k::D | k::R;

    fn fires(frames: &[u32]) -> bool {
        let step: NativeMove = serde_json::from_value(
            json!({"id": "step", "name": "step", "input": "F, F", "kind": "movement", "anim": "a"}),
        )
        .unwrap();
        let mut history = InputHistory::default();
        for bits in frames {
            history.push(*bits, 1);
        }
        match_command(&history, &parse_command("step", &command_of(&step), 15, 4))
    }

    #[test]
    fn two_taps_of_the_same_direction_step() {
        assert!(fires(&[0, k::R, k::R, 0, 0, k::R]));
        assert!(fires(&[0, k::R, 0, k::R]));
    }

    #[test]
    fn a_double_quarter_circle_is_not_a_step() {
        for ticks in 1..=4 {
            let motion = [0, k::D, DOWN_FORWARD, k::R, k::D, DOWN_FORWARD, k::R];
            let frames: Vec<u32> = motion
                .iter()
                .flat_map(|bits| std::iter::repeat_n(*bits, ticks))
                .collect();
            assert!(!fires(&frames), "{ticks} ticks per direction");
        }
    }

    #[test]
    fn only_movement_is_rewritten() {
        let special: NativeMove = serde_json::from_value(
            json!({"id": "s", "name": "s", "input": "F, F, x", "kind": "special", "anim": "a"}),
        )
        .unwrap();
        assert_eq!(command_of(&special), "F, F, x");
    }
}
