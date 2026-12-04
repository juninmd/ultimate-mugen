pub fn next(frames: &[u32], cursor: &mut usize) -> u32 {
    let bits = frames.get(*cursor).copied().unwrap_or(0);
    *cursor += 1;
    bits
}

#[cfg(test)]
mod tests {
    use super::next;

    #[test]
    fn cursor_advances_every_call_even_past_the_end() {
        let frames = [3, 5];
        let mut cursor = 0;
        assert_eq!(next(&frames, &mut cursor), 3);
        assert_eq!(next(&frames, &mut cursor), 5);
        assert_eq!(next(&frames, &mut cursor), 0);
        assert_eq!(cursor, 3);
    }
}
