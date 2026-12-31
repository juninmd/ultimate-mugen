use crate::Reader;

pub(crate) fn expand(plte: &[u8], trns: Option<&[u8]>) -> Vec<u8> {
    let mut pal = vec![0u8; 1024];
    for (c, (rgb, out)) in plte
        .as_chunks::<3>()
        .0
        .iter()
        .zip(pal.as_chunks_mut::<4>().0)
        .enumerate()
    {
        out[..3].copy_from_slice(rgb);
        out[3] = trns.and_then(|t| t.get(c).copied()).unwrap_or(255);
    }
    pal
}

pub fn palette_of(buf: &[u8]) -> Option<Vec<u8>> {
    let r = Reader(buf);
    if buf.get(12..16) != Some(b"IHDR") || r.u8(25) != 3 {
        return None;
    }
    let (mut plte, mut trns) = (None, None);
    let mut at = 8usize;
    while let Some(kind) = buf.get(at + 4..at + 8) {
        let len = r.u32be(at) as usize;
        let data = buf.get(at + 8..(at + 8).saturating_add(len));
        match kind {
            b"PLTE" => plte = data,
            b"tRNS" => trns = data,
            b"IDAT" | b"IEND" => break,
            _ => {}
        }
        at = (at + 12).saturating_add(len);
        if at >= buf.len() {
            break;
        }
    }
    plte.map(|plte| expand(plte, trns))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::png::decode_png;
    use crate::png_encode::{encode_palette_png, encode_rgba_png};

    #[test]
    fn the_palette_read_from_the_header_is_the_decoded_one() {
        let colors: [[u8; 4]; 256] =
            std::array::from_fn(|k| [k as u8, 255 - k as u8, 7, if k == 0 { 0 } else { 255 }]);
        let file = encode_palette_png(2, 1, &[1, 2], &colors, 9);
        assert_eq!(palette_of(&file), decode_png(&file).unwrap().palette);
    }

    #[test]
    fn a_true_colour_or_cut_file_has_no_palette() {
        assert_eq!(palette_of(&encode_rgba_png(1, 1, &[1, 2, 3, 4], 9)), None);
        assert_eq!(palette_of(&[0x89, 0x50]), None);
    }
}
