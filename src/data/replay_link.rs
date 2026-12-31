use super::replays::StoredReplay;
#[cfg(any(target_arch = "wasm32", test))]
use super::replays::{MAX_REPLAY_FRAMES, MAX_REPLAY_RUNS};

const MAGIC: &[u8] = b"UR1";
#[cfg(any(target_arch = "wasm32", test))]
pub const MAX_LINK_CHARS: usize = 4 * 1024 * 1024;
const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

pub fn encode(replay: &StoredReplay) -> String {
    let slots = replay.runs.first().map(|r| r.1.len()).unwrap_or(2);
    let mut meta = replay.clone();
    meta.netplay = None;
    meta.runs = vec![(1, vec![0; slots])];
    let meta = meta.to_json();
    let mut out = MAGIC.to_vec();
    put(&mut out, meta.len() as u64);
    out.extend_from_slice(meta.as_bytes());
    put(&mut out, slots as u64);
    put(&mut out, replay.runs.len() as u64);
    for (n, bits) in &replay.runs {
        put(&mut out, *n as u64);
        for slot in 0..slots {
            put(&mut out, bits.get(slot).copied().unwrap_or(0) as u64);
        }
    }
    base64url(&out)
}

#[cfg(any(target_arch = "wasm32", test))]
pub fn decode(text: &str) -> Result<StoredReplay, String> {
    if text.len() > MAX_LINK_CHARS {
        return Err("Replay inválido: link grande demais".into());
    }
    let bytes = unbase64url(text.trim()).ok_or("Replay inválido: link corrompido")?;
    let rest = bytes
        .strip_prefix(MAGIC)
        .ok_or("Replay inválido: link de outra versão")?;
    let mut r = Reader { bytes: rest, at: 0 };
    let meta_len = r.len(rest.len())?;
    let meta =
        std::str::from_utf8(r.take(meta_len)?).map_err(|_| "Replay inválido: link corrompido")?;
    let mut replay = StoredReplay::from_json(meta)?;
    let slots = r.len(64)?;
    if slots == 0 {
        return Err("Replay inválido: número de lutadores inválido".into());
    }
    let count = r.len(MAX_REPLAY_RUNS)?;
    let mut runs = Vec::with_capacity(count.min(r.remaining()));
    let mut frames: u32 = 0;
    for _ in 0..count {
        let n = u32::try_from(r.varint()?).map_err(|_| "Replay inválido: trecho grande demais")?;
        if n == 0 {
            return Err("Replay inválido: trecho vazio".into());
        }
        frames = frames
            .checked_add(n)
            .filter(|f| *f <= MAX_REPLAY_FRAMES)
            .ok_or("Replay inválido: número de quadros excede o limite")?;
        let mut bits = Vec::with_capacity(slots);
        for _ in 0..slots {
            bits.push(
                u32::try_from(r.varint()?)
                    .map_err(|_| "Replay inválido: entrada fora do limite")?,
            );
        }
        runs.push((n, bits));
    }
    if runs.is_empty() || r.remaining() != 0 {
        return Err("Replay inválido: link corrompido".into());
    }
    replay.runs = runs;
    Ok(replay)
}

fn put(out: &mut Vec<u8>, mut v: u64) {
    loop {
        let byte = (v & 0x7f) as u8;
        v >>= 7;
        if v == 0 {
            out.push(byte);
            return;
        }
        out.push(byte | 0x80);
    }
}

#[cfg(any(target_arch = "wasm32", test))]
struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

#[cfg(any(target_arch = "wasm32", test))]
impl<'a> Reader<'a> {
    fn remaining(&self) -> usize {
        self.bytes.len() - self.at
    }

    fn varint(&mut self) -> Result<u64, String> {
        let mut v = 0u64;
        for shift in (0..64).step_by(7) {
            let byte = *self
                .bytes
                .get(self.at)
                .ok_or("Replay inválido: link truncado")?;
            self.at += 1;
            v |= u64::from(byte & 0x7f) << shift;
            if byte & 0x80 == 0 {
                return Ok(v);
            }
        }
        Err("Replay inválido: link corrompido".into())
    }

    fn len(&mut self, max: usize) -> Result<usize, String> {
        usize::try_from(self.varint()?)
            .ok()
            .filter(|v| *v <= max)
            .ok_or_else(|| "Replay inválido: link corrompido".into())
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        let end = self
            .at
            .checked_add(n)
            .filter(|e| *e <= self.bytes.len())
            .ok_or("Replay inválido: link truncado")?;
        let out = &self.bytes[self.at..end];
        self.at = end;
        Ok(out)
    }
}

fn base64url(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0u32, |acc, (i, b)| acc | u32::from(*b) << (16 - 8 * i));
        for i in 0..=chunk.len() {
            out.push(ALPHABET[(n >> (18 - 6 * i) & 63) as usize] as char);
        }
    }
    out
}

#[cfg(any(target_arch = "wasm32", test))]
fn sextet(c: u8) -> Option<u32> {
    Some(match c {
        b'A'..=b'Z' => c - b'A',
        b'a'..=b'z' => c - b'a' + 26,
        b'0'..=b'9' => c - b'0' + 52,
        b'-' => 62,
        b'_' => 63,
        _ => return None,
    } as u32)
}

#[cfg(any(target_arch = "wasm32", test))]
fn unbase64url(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0u32);
    for c in text.bytes() {
        let v = sextet(c)?;
        acc = acc << 6 | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    (bits < 6 && acc == 0).then_some(out)
}

#[cfg(test)]
#[path = "replay_link_tests.rs"]
mod tests;
