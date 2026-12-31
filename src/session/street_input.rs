use ume_engine::input::k;

const WALKS: [(u32, u32); 4] = [
    (k::U, k::LANE_UP),
    (k::D, k::LANE_DOWN),
    (k::LANE_UP, k::JUMP),
    (k::LANE_DOWN, k::DODGE),
];

pub(super) fn steer(raw: u32) -> u32 {
    let held = raw & !k::LANE_MASK | k::MOTION;
    WALKS
        .into_iter()
        .filter(|(key, _)| raw & key != 0)
        .fold(held, |bits, (_, means)| bits | means)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn up_and_down_walk_the_street_and_still_feed_the_motions() {
        assert_eq!(steer(k::U | k::R), k::LANE_UP | k::U | k::R | k::MOTION);
        assert_eq!(steer(k::D | k::X), k::LANE_DOWN | k::D | k::X | k::MOTION);
    }

    #[test]
    fn jump_and_dodge_use_the_keys_of_the_3d_arena() {
        assert_eq!(steer(k::LANE_UP), k::JUMP | k::MOTION);
        assert_eq!(
            steer(k::LANE_DOWN | k::D),
            k::DODGE | k::LANE_DOWN | k::D | k::MOTION
        );
    }
}
