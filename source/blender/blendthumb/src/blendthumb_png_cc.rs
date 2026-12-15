//! Rust port of upstream Blender file `source/blender/blendthumb/src/blendthumb_png.cc` (commit 7d892b4e).
//! GPL-2.0-or-later. Logic reimplemented; OS/library calls are recorded
//! as action values for the host layer to execute.

pub const ORIGINAL_PATH: &str = "source/blender/blendthumb/src/blendthumb_png.cc";
pub const ORIGINAL_LINES: u32 = 147;
pub const STATUS: &str = "written";


#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Thumbnail { pub data: Vec<u8>, pub width: i32, pub height: i32 }

pub const PNG_CHUNK_EXTRA: usize = 12; // length + tag + crc
pub const PNG_SIGNATURE: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];

pub const fn make_id(a: u8, b: u8, c: u8, d: u8) -> u32 {
    ((d as u32) << 24) | ((c as u32) << 16) | ((b as u32) << 8) | (a as u32)
}

/// CRC-32 (IEEE, as zlib crc32) computed bitwise; no table needed at thumbnail sizes.
pub fn crc32(mut crc: u32, data: &[u8]) -> u32 {
    crc = !crc;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 { crc = if crc & 1 != 0 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 }; }
    }
    !crc
}
pub fn adler32(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for &x in data { a = (a + x as u32) % 65521; b = (b + a) % 65521; }
    (b << 16) | a
}

/// zlib stream at Z_NO_COMPRESSION: stored DEFLATE blocks (max 65535 bytes each).
pub fn zlib_compress_stored(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x78, 0x01];
    if data.is_empty() { out.extend([1, 0, 0, 0xFF, 0xFF]); }
    let mut chunks = data.chunks(65535).peekable();
    while let Some(c) = chunks.next() {
        out.push(if chunks.peek().is_none() { 1 } else { 0 });
        out.extend((c.len() as u16).to_le_bytes());
        out.extend((!(c.len() as u16)).to_le_bytes());
        out.extend(c);
    }
    out.extend(adler32(data).to_be_bytes());
    out
}

fn extend_be_i32(out: &mut Vec<u8>, v: i32) { out.extend(v.to_be_bytes()); }

pub fn png_chunk_create(out: &mut Vec<u8>, tag: u32, data: &[u8]) {
    let tag_bytes = tag.to_le_bytes(); // MAKE_ID byte order is the tag spelling
    let crc = crc32(crc32(0, &tag_bytes), data);
    extend_be_i32(out, data.len() as i32);
    out.extend(tag_bytes);
    out.extend(data);
    extend_be_i32(out, crc as i32);
}

/// Each scanline prefixed with filter-type byte 0x00.
pub fn filtered_rows_from_thumb(thumb: &Thumbnail) -> Vec<u8> {
    let line = thumb.width.max(0) as usize * 4;
    let mut out = Vec::with_capacity(thumb.height.max(0) as usize * (line + 1));
    for i in 0..thumb.height.max(0) as usize {
        out.push(0x00);
        out.extend(&thumb.data[i * line..(i + 1) * line]);
    }
    out
}

pub fn blendthumb_create_png_data_from_thumb(thumb: &Thumbnail) -> Option<Vec<u8>> {
    if thumb.data.is_empty() { return None; }
    let image_data = zlib_compress_stored(&filtered_rows_from_thumb(thumb));
    let mut ihdr = Vec::with_capacity(13);
    extend_be_i32(&mut ihdr, thumb.width);
    extend_be_i32(&mut ihdr, thumb.height);
    ihdr.extend([0x08, 0x06, 0x00, 0x00, 0x00]); // depth, RGBA, compression, filter, interlace
    let mut png = Vec::with_capacity(8 + ihdr.len() + image_data.len() + 3 * PNG_CHUNK_EXTRA);
    png.extend(PNG_SIGNATURE);
    png_chunk_create(&mut png, make_id(b'I', b'H', b'D', b'R'), &ihdr);
    png_chunk_create(&mut png, make_id(b'I', b'D', b'A', b'T'), &image_data);
    png_chunk_create(&mut png, make_id(b'I', b'E', b'N', b'D'), &[]);
    Some(png)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn known_crc_and_png_shape() {
        assert_eq!(crc32(0, b"123456789"), 0xCBF4_3926);
        assert_eq!(adler32(b"Wikipedia"), 0x11E6_0398);
        let t = Thumbnail { data: vec![255, 0, 0, 255], width: 1, height: 1 };
        let png = blendthumb_create_png_data_from_thumb(&t).unwrap();
        assert_eq!(&png[..8], &PNG_SIGNATURE);
        assert_eq!(&png[12..16], b"IHDR");
        assert_eq!(&png[png.len() - 8..png.len() - 4], b"IEND");
        assert!(blendthumb_create_png_data_from_thumb(&Thumbnail::default()).is_none());
    }
}
