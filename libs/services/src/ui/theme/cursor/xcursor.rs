<<<<<<< HEAD
use super::{premultiply, CursorImage};
=======
use super::{premultiply, CursorFrame, CursorImage};
>>>>>>> refs/remotes/origin/main

const HEADER_MAGIC: &[u8; 4] = b"Xcur";
const IMAGE_TYPE: u32 = 0xfffd_0002;
const HEADER_LEN: usize = 16;
const TOC_ENTRY_LEN: usize = 12;
const IMAGE_HEADER_LEN: usize = 36;
const MAX_TOC_ENTRIES: usize = 4096;
const MAX_DIMENSION: u32 = 512;

fn read_u32(data: &[u8], offset: usize) -> Option<u32> {
    let bytes = data.get(offset..offset.checked_add(4)?)?;
    Some(u32::from_le_bytes(bytes.try_into().ok()?))
}

pub fn parse_xcursor(data: &[u8], preferred_size: u32) -> Option<CursorImage> {
    parse_xcursor_frames(data, preferred_size)
        .into_iter()
        .next()
        .map(|frame| frame.image)
}

pub fn parse_xcursor_frames(data: &[u8], preferred_size: u32) -> Vec<CursorFrame> {
    if data.len() < HEADER_LEN || &data[..4] != HEADER_MAGIC {
        return Vec::new();
    }

    let Some(header_len) = read_u32(data, 4).map(|v| v as usize) else {
        return Vec::new();
    };
    if header_len < HEADER_LEN || header_len > data.len() {
        return Vec::new();
    }
<<<<<<< HEAD
    let version = read_u32(data, 8)?;
=======
    let Some(version) = read_u32(data, 8) else {
        return Vec::new();
    };
>>>>>>> refs/remotes/origin/main
    if version >> 16 != 1 {
        return Vec::new();
    }
    let Some(ntoc) = read_u32(data, 12).map(|v| v as usize) else {
        return Vec::new();
    };
    if ntoc == 0 || ntoc > MAX_TOC_ENTRIES {
        return Vec::new();
    }
    let Some(toc_end) = ntoc
        .checked_mul(TOC_ENTRY_LEN)
        .and_then(|len| header_len.checked_add(len))
    else {
        return Vec::new();
    };
    if toc_end > data.len() {
        return Vec::new();
    }

    let mut entries = Vec::new();
    let mut best_distance: Option<i64> = None;
    for i in 0..ntoc {
        let entry = header_len + i * TOC_ENTRY_LEN;
        let (Some(kind), Some(subtype), Some(offset)) = (
            read_u32(data, entry),
            read_u32(data, entry + 4),
            read_u32(data, entry + 8).map(|v| v as usize),
        ) else {
            return Vec::new();
        };

        if kind != IMAGE_TYPE {
            continue;
        }

        let distance = (subtype as i64 - preferred_size as i64).abs();
        if best_distance.is_none_or(|best| distance < best) {
            best_distance = Some(distance);
        }
        entries.push((subtype, offset));
    }

    let Some(best_distance) = best_distance else {
        return Vec::new();
    };
    let Some(target_subtype) = entries
        .iter()
        .find(|(subtype, _)| (*subtype as i64 - preferred_size as i64).abs() == best_distance)
        .map(|(subtype, _)| *subtype)
    else {
        return Vec::new();
    };

    entries
        .into_iter()
        .filter(|(subtype, _)| *subtype == target_subtype)
        .filter_map(|(_, offset)| parse_chunk(data, offset))
        .collect()
}

fn parse_chunk(data: &[u8], offset: usize) -> Option<CursorFrame> {
    let chunk_header_len = read_u32(data, offset)? as usize;
    if chunk_header_len < IMAGE_HEADER_LEN || read_u32(data, offset + 4)? != IMAGE_TYPE {
        return None;
    }
    if read_u32(data, offset + 12)? != 1 {
        return None;
    }

    let width = read_u32(data, offset + 16)?;
    let height = read_u32(data, offset + 20)?;
    let xhot = read_u32(data, offset + 24)?;
    let yhot = read_u32(data, offset + 28)?;
    let delay_ms = read_u32(data, offset + 32)?.max(16);

    if width == 0
        || height == 0
        || width > MAX_DIMENSION
        || height > MAX_DIMENSION
        || xhot >= width
        || yhot >= height
    {
        return None;
    }

    let count = width as usize * height as usize;
    let pixels_start = offset.checked_add(chunk_header_len)?;
    let pixels_end = pixels_start.checked_add(count.checked_mul(4)?)?;
    if pixels_end > data.len() {
        return None;
    }

    let mut pixels = Vec::with_capacity(count * 4);
    for index in 0..count {
        let argb = read_u32(data, pixels_start + index * 4)?;
        let a = (argb >> 24) as u8;
        let r = ((argb >> 16) & 0xff) as u8;
        let g = ((argb >> 8) & 0xff) as u8;
        let b = (argb & 0xff) as u8;

        pixels.extend_from_slice(&[premultiply(b, a), premultiply(g, a), premultiply(r, a), a]);
    }

    Some(CursorFrame {
        image: CursorImage {
            width,
            height,
            xhot,
            yhot,
            pixels,
        },
        delay_ms,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argb(r: u8, g: u8, b: u8, a: u8) -> u32 {
        ((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | b as u32
    }

    fn write_u32(bytes: &mut Vec<u8>, value: u32) {
        bytes.extend_from_slice(&value.to_le_bytes());
    }

    fn make_xcursor(sizes: &[u32], width: u32, height: u32) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(HEADER_MAGIC);
        write_u32(&mut bytes, HEADER_LEN as u32);
        write_u32(&mut bytes, 1 << 16);
        write_u32(&mut bytes, sizes.len() as u32);

        let mut offsets = Vec::new();
        let mut cursor = HEADER_LEN + sizes.len() * TOC_ENTRY_LEN;
        for _ in sizes {
            offsets.push(cursor);
            cursor += IMAGE_HEADER_LEN + (width * height * 4) as usize;
        }

        for (size, offset) in sizes.iter().zip(offsets.iter()) {
            write_u32(&mut bytes, IMAGE_TYPE);
            write_u32(&mut bytes, *size);
            write_u32(&mut bytes, *offset as u32);
        }

        for (size, offset) in sizes.iter().zip(offsets.iter()) {
            bytes.resize(*offset, 0);
            write_u32(&mut bytes, IMAGE_HEADER_LEN as u32);
            write_u32(&mut bytes, IMAGE_TYPE);
            write_u32(&mut bytes, *size);
            write_u32(&mut bytes, 1);
            write_u32(&mut bytes, width);
            write_u32(&mut bytes, height);
            write_u32(&mut bytes, 1);
            write_u32(&mut bytes, 1);
            write_u32(&mut bytes, 0);
            for _ in 0..width * height {
                write_u32(&mut bytes, argb(*size as u8, 20, 30, 255));
            }
        }

        bytes
    }

    #[test]
    fn parses_xcursor_header_and_pixels() {
        let data = make_xcursor(&[24, 32], 2, 2);
        let image = parse_xcursor(&data, 24).expect("valid xcursor should parse");

        assert_eq!(image.width, 2);
        assert_eq!(image.height, 2);
        assert_eq!(image.xhot, 1);
        assert_eq!(image.yhot, 1);
        assert_eq!(image.pixels.len(), 16);
        assert_eq!(image.pixels[..4], [30, 20, 24, 255]);
    }

    #[test]
    fn picks_closest_nominal_size() {
        let data = make_xcursor(&[16, 32, 48], 2, 2);
        let image = parse_xcursor(&data, 30).expect("valid xcursor should parse");
        assert_eq!(image.pixels[2], 32);
    }

    #[test]
    fn rejects_invalid_files() {
        assert!(parse_xcursor(b"nope", 24).is_none());
        assert!(parse_xcursor(&[], 24).is_none());
        assert!(parse_xcursor(&make_xcursor(&[24], 2, 2)[..20], 24).is_none());
    }

    #[test]
    fn parses_multiple_animated_frames_for_target_size() {
        let data = make_xcursor(&[24, 24, 32], 2, 2);
        let frames = parse_xcursor_frames(&data, 24);
        assert_eq!(frames.len(), 2);
        assert_eq!(frames[0].delay_ms, 16);
    }
}
