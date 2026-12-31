use super::super::replays::{NetplayConfig, StoredRules};
use super::*;

fn sample(frames: u32) -> StoredReplay {
    let rec: Vec<Vec<u32>> = (0..frames)
        .map(|i| {
            vec![
                if i % 7 == 0 { 4 } else { 0 },
                if i % 11 == 0 { 8 } else { 1 << 20 },
            ]
        })
        .collect();
    StoredReplay {
        label: "Kaito vs Sylene".into(),
        saved_at: 1_765_000_000,
        mode: "Cpu".into(),
        chars: ["kaito".into(), "sylene".into()],
        stage: "dojo".into(),
        palettes: [1, 2],
        member_palettes: vec![],
        seed: 0x2545_f491,
        life: [1.0, 1.0],
        teams: None,
        simul: false,
        tag: false,
        rules: StoredRules::from_json(None),
        netplay: Some(NetplayConfig {
            side: 0,
            peer: "203.0.113.7:7001".into(),
            port: 7000,
            delay: 2,
            rollback_window: 12,
            players: 2,
            spectate: false,
        }),
        runs: StoredReplay::from_stream(&rec),
    }
}

#[test]
fn round_trip_keeps_the_fight_and_drops_the_peer_address() {
    let replay = sample(3600);
    let link = encode(&replay);
    assert!(link
        .bytes()
        .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_'));
    let back = decode(&link).expect("valid link");
    assert_eq!(back.stream(), replay.stream());
    assert_eq!(
        (back.seed, back.chars.clone(), back.stage.clone()),
        (replay.seed, replay.chars.clone(), replay.stage.clone())
    );
    assert_eq!(back.netplay, None);
}

#[test]
fn a_minute_of_fight_fits_in_a_link() {
    let link = encode(&sample(3600));
    assert!(link.len() < 24 * 1024, "{}", link.len());
}

#[test]
fn tampered_links_are_rejected_without_panicking() {
    let link = encode(&sample(600));
    assert!(decode("").is_err());
    assert!(decode("not a link!").is_err());
    assert!(decode(&link[..link.len() / 2]).is_err());
    let mut extra = link.clone();
    extra.push_str("AAAA");
    assert!(decode(&extra).is_err());
    let mut flipped = link.into_bytes();
    let mid = flipped.len() / 3;
    flipped[mid] = if flipped[mid] == b'A' { b'B' } else { b'A' };
    let _ = decode(&String::from_utf8(flipped).unwrap());
}

#[test]
fn oversized_and_bogus_run_counts_are_refused() {
    assert!(decode(&"A".repeat(MAX_LINK_CHARS + 1)).is_err());
    let mut bytes = MAGIC.to_vec();
    put(&mut bytes, u64::MAX);
    assert!(decode(&base64url(&bytes)).is_err());
}

#[test]
fn base64url_round_trips_every_tail_length() {
    for n in 0..8u8 {
        let data: Vec<u8> = (0..n).map(|i| i.wrapping_mul(37)).collect();
        assert_eq!(unbase64url(&base64url(&data)).unwrap(), data);
    }
}
