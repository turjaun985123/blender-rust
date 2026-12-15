//! Font thumbnails and previews. Glyph rendering sits behind a
//! provider trait; sizing/layout math and the cache-version hash are
//! ported directly.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/thumbs_font.cc";
pub const ORIGINAL_LINES: u32 = 96;
pub const STATUS: &str =
    "written-partial: BLF glyph rendering behind provider trait";

pub const FONT_THUMB_VERSION: &str = "1.0.1";
pub const DEFAULT_SAMPLE: &str = "ABCDabefg&0123";

#[derive(Clone, Debug, Default)]
pub struct ImBuf {
    pub x: i32,
    pub y: i32,
    pub channels: i32,
    pub byte_data: Option<Vec<u8>>,
    pub metadata: Vec<(String, String)>,
}

fn white_transparent(x: i32, y: i32) -> ImBuf {
    let mut data = vec![0u8; (x.max(0) * y.max(0) * 4) as usize];
    for px in data.chunks_exact_mut(4) {
        px[0] = 255; px[1] = 255; px[2] = 255; px[3] = 0;
    }
    ImBuf { x, y, channels: 4, byte_data: Some(data), metadata: vec![] }
}

/// Stand-in for the blenfont calls upstream.
pub trait FontRenderer {
    /// Draw a thumbnail preview into RGBA bytes; false on failure.
    fn thumb_preview(&self, filepath: &str, data: &mut [u8],
                     width: i32, height: i32, channels: i32) -> bool;
    /// Load a font (or the built-in one); None on failure.
    fn load(&self, filepath: &str, builtin: bool) -> Option<i32>;
    fn unload(&self, font_id: i32);
    /// Measure text at the given style size: (width, height).
    fn measure(&self, font_id: i32, size: f32, text: &str) -> (f32, f32);
    fn draw(&self, font_id: i32, size: f32, position: [f32; 3],
            color: [f32; 4], data: &mut [u8], width: i32, height: i32,
            text: &str);
}

pub fn imb_thumb_load_font<R: FontRenderer>(renderer: &R, filepath: &str,
                                            x: u32, y: u32) -> Option<ImBuf> {
    let mut ibuf = white_transparent(x as i32, y as i32);
    ibuf.metadata.push(("Thumb::Source".to_string(), "font".to_string()));
    let ok = {
        let data = ibuf.byte_data.as_mut().unwrap();
        renderer.thumb_preview(filepath, data, ibuf.x, ibuf.y, ibuf.channels)
    };
    if ok { Some(ibuf) } else { None }
}

/// MD5 hex digest of the version string including its NUL terminator,
/// matching the upstream sizeof() call. Used to invalidate cached
/// font thumbnails when preview generation changes.
pub fn imb_thumb_load_font_get_hash() -> String {
    let mut data = FONT_THUMB_VERSION.as_bytes().to_vec();
    data.push(0);
    md5_hexdigest(&data)
}

pub fn imb_font_preview<R: FontRenderer>(renderer: &R, filepath: &str,
                                         width: u32, color: [f32; 4],
                                         sample_text: Option<&str>) -> Option<ImBuf> {
    // The built-in font path starts with '<' and is always loaded.
    let is_builtin = filepath.starts_with('<');
    let font_id = renderer.load(filepath, is_builtin)?;
    let sample = sample_text.unwrap_or(DEFAULT_SAMPLE);
    let (name_w, name_h) = renderer.measure(font_id, 50.0, sample);
    if name_w <= 0.0 {
        renderer.unload(font_id);
        return None;
    }
    let scale = width as f32 / name_w * 0.98;
    let style_size = scale * 50.0;
    let scaled_h = name_h * scale;
    let height = (scaled_h * 1.8) as i32;
    let mut ibuf = white_transparent(width as i32, height);
    {
        let data = ibuf.byte_data.as_mut().unwrap();
        renderer.draw(font_id, style_size,
                      [0.0, height as f32 * 0.3, 0.0], color,
                      data, width as i32, height, sample);
    }
    renderer.unload(font_id);
    Some(ibuf)
}

// Small local MD5 (same algorithm as the thumbnail name hash).
fn md5_hexdigest(data: &[u8]) -> String {
    const S: [u32; 64] = [
        7,12,17,22, 7,12,17,22, 7,12,17,22, 7,12,17,22,
        5,9,14,20, 5,9,14,20, 5,9,14,20, 5,9,14,20,
        4,11,16,23, 4,11,16,23, 4,11,16,23, 4,11,16,23,
        6,10,15,21, 6,10,15,21, 6,10,15,21, 6,10,15,21,
    ];
    let mut msg = data.to_vec();
    let bit_len = (data.len() as u64) * 8;
    msg.push(0x80);
    while msg.len() % 64 != 56 { msg.push(0); }
    msg.extend_from_slice(&bit_len.to_le_bytes());
    let (mut a0, mut b0, mut c0, mut d0) =
        (0x67452301u32, 0xefcdab89u32, 0x98badcfeu32, 0x10325476u32);
    for chunk in msg.chunks_exact(64) {
        let mut m = [0u32; 16];
        for i in 0..16 {
            m[i] = u32::from_le_bytes([chunk[i * 4], chunk[i * 4 + 1],
                                       chunk[i * 4 + 2], chunk[i * 4 + 3]]);
        }
        let (mut a, mut b, mut c, mut d) = (a0, b0, c0, d0);
        for i in 0..64 {
            let (f, g) = match i / 16 {
                0 => ((b & c) | (!b & d), i),
                1 => ((d & b) | (!d & c), (5 * i + 1) % 16),
                2 => (b ^ c ^ d, (3 * i + 5) % 16),
                _ => (c ^ (b | !d), (7 * i) % 16),
            };
            let k = (((i + 1) as f64).sin().abs() * 4294967296.0) as u32;
            let tmp = d;
            d = c;
            c = b;
            b = b.wrapping_add(
                a.wrapping_add(f).wrapping_add(k).wrapping_add(m[g])
                    .rotate_left(S[i]));
            a = tmp;
        }
        a0 = a0.wrapping_add(a);
        b0 = b0.wrapping_add(b);
        c0 = c0.wrapping_add(c);
        d0 = d0.wrapping_add(d);
    }
    let mut out = String::with_capacity(32);
    for word in [a0, b0, c0, d0] {
        for byte in word.to_le_bytes() { out.push_str(&format!("{byte:02x}")); }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Fake;
    impl FontRenderer for Fake {
        fn thumb_preview(&self, _f: &str, _d: &mut [u8], _w: i32, _h: i32,
                         _c: i32) -> bool { true }
        fn load(&self, _f: &str, _b: bool) -> Option<i32> { Some(1) }
        fn unload(&self, _id: i32) {}
        fn measure(&self, _id: i32, _s: f32, text: &str) -> (f32, f32) {
            (text.len() as f32 * 10.0, 20.0)
        }
        fn draw(&self, _id: i32, _s: f32, _p: [f32; 3], _c: [f32; 4],
                _d: &mut [u8], _w: i32, _h: i32, _t: &str) {}
    }
    #[test]
    fn hash_is_stable_hex() {
        let hash = imb_thumb_load_font_get_hash();
        assert_eq!(hash.len(), 32);
        assert!(hash.chars().all(|c| c.is_ascii_hexdigit()));
    }
    #[test]
    fn preview_layout() {
        let img = imb_font_preview(&Fake, "<builtin>", 140, [0.0, 0.0, 0.0, 1.0],
                                   None).unwrap();
        assert_eq!(img.x, 140);
        assert!(img.y > 0);
        let thumb = imb_thumb_load_font(&Fake, "x.ttf", 128, 128).unwrap();
        assert_eq!(&thumb.byte_data.unwrap()[0..4], &[255, 255, 255, 0]);
    }
}
