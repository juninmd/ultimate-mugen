/// Frame data for a move: startup, active, recovery frames and advantage on block/hit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameData {
    /// Number of frames from input to first active frame (startup).
    pub startup: i32,
    /// Number of frames the move can hit the opponent (active).
    pub active: i32,
    /// Number of frames until the player can act again after the move (recovery).
    pub recovery: i32,
    /// Frame advantage on block: positive = opponent is at advantage, negative = player is at advantage.
    pub block_advantage: i32,
    /// Frame advantage on hit: positive = player is at advantage, negative = opponent is at advantage.
    pub hit_advantage: i32,
}

impl FrameData {
    /// Creates frame data with all zeros (unknown/unspecified).
    pub const fn unknown() -> Self {
        Self {
            startup: 0,
            active: 0,
            recovery: 0,
            block_advantage: 0,
            hit_advantage: 0,
        }
    }

    /// Returns true if all values are zero (unknown).
    pub fn is_unknown(self) -> bool {
        self.startup == 0 && self.active == 0 && self.recovery == 0 && self.block_advantage == 0 && self.hit_advantage == 0
    }
}

/// Displays frame data as a string label for the UI/toast.
pub fn frame_data_label(fd: FrameData) -> String {
    if fd.is_unknown() {
        "?" .to_string()
    } else {
        let startup = fd.startup.max(1);
        let active = fd.active.max(1);
        let recovery = fd.recovery.max(1);
        let block = fd.block_advantage;
        let hit = fd.hit_advantage;
        format!("S:{startup} A:{active} R:{recovery} B:{block} H:{hit}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_data_unknown_is_detected() {
        let fd = FrameData::unknown();
        assert!(fd.is_unknown());
        assert_eq!(fd.startup, 0);
        assert_eq!(fd.active, 0);
        assert_eq!(fd.recovery, 0);
        assert_eq!(fd.block_advantage, 0);
        assert_eq!(fd.hit_advantage, 0);
    }

    #[test]
    fn frame_data_label_unknown() {
        let fd = FrameData::unknown();
        let label = frame_data_label(fd);
        assert_eq!(label, "?");
    }

    #[test]
    fn frame_data_label_has_values() {
        let fd = FrameData {
            startup: 7,
            active: 5,
            recovery: 18,
            block_advantage: -3,
            hit_advantage: 4,
        };
        let label = frame_data_label(fd);
        assert!(label.contains("S:7"));
        assert!(label.contains("A:5"));
        assert!(label.contains("R:18"));
        assert!(label.contains("B:-3"));
        assert!(label.contains("H:4"));
    }
}
