//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_PathUtils.hh`.
//!
//! Declaration of the URL percent-decoder used for dropped file paths
//! (e.g. `file:///a%20b/test` becomes `file:///a b/test`).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_PathUtils.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 26;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// `GHOST_URL_decode`: decode `src` into a caller-sized buffer, returning
/// bytes written. Output clips at the buffer end (upstream only asserts).
pub fn url_decode(dst: &mut [u8], src: &[u8]) -> usize {
    let mut written = 0usize;
    let mut i = 0usize;
    while i < src.len() {
        if src[i] != b'%' {
            if written < dst.len() {
                dst[written] = src[i];
                written += 1;
            }
            i += 1;
            continue;
        }
        let pair = (src.get(i + 1).copied(), src.get(i + 2).copied());
        match pair {
            (Some(h), Some(l)) if h.is_ascii_hexdigit() && l.is_ascii_hexdigit() => {
                let value = (h as char).to_digit(16).unwrap() * 16
                    + (l as char).to_digit(16).unwrap();
                if written < dst.len() {
                    dst[written] = value as u8;
                    written += 1;
                }
                i += 3;
            }
            _ => {
                // Upstream drops '%' and the following character.
                i += 2;
            }
        }
    }
    written
}

/// `GHOST_URL_decode_alloc`: allocating variant. Upstream measures the
/// result with `strlen`, so a decoded NUL truncates; preserved.
pub fn url_decode_alloc(src: &[u8]) -> Vec<u8> {
    let mut buf = vec![0u8; src.len()];
    let written = url_decode(&mut buf, src);
    buf.truncate(written);
    if let Some(nul) = buf.iter().position(|&b| b == 0) {
        buf.truncate(nul);
    }
    buf
}

pub fn url_decode_str(src: &str) -> String {
    String::from_utf8_lossy(&url_decode_alloc(src.as_bytes())).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn decodes_percent_escapes() {
        assert_eq!(url_decode_str("file:///a%20b/test"), "file:///a b/test");
        assert_eq!(url_decode_str("%41%42"), "AB");
        assert_eq!(url_decode_str("plain"), "plain");
    }
}
