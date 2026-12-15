//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_PathUtils.cc`.
//!
//! Percent-decoding state machine (`STATE_SEARCH` / `STATE_CONVERTING`)
//! plus the allocating wrapper. Faithful quirks, preserved deliberately:
//! an invalid escape drops the `%` and the next character (the one after
//! is re-scanned); a decoded NUL truncates the allocating variant (it is
//! measured with `strlen`); a trailing incomplete escape is dropped.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_PathUtils.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 104;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// `DecodeState_e`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DecodeState {
    #[default]
    Search = 0,
    Converting = 1,
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// `GHOST_URL_decode`: decode `src` into `dst`, returning bytes written.
/// Upstream zeroes the destination first and appends; bytes past the
/// written count are zeroed the same way, output clips at the end.
pub fn url_decode(dst: &mut [u8], src: &[u8]) -> usize {
    for slot in dst.iter_mut() {
        *slot = 0;
    }
    let mut state = DecodeState::Search;
    let mut written = 0usize;
    let mut i = 0usize;
    while i < src.len() {
        match state {
            DecodeState::Search => {
                if src[i] == b'%' {
                    state = DecodeState::Converting;
                } else if written < dst.len() {
                    dst[written] = src[i];
                    written += 1;
                }
                i += 1;
            }
            DecodeState::Converting => {
                state = DecodeState::Search;
                let pair = (src.get(i).copied(), src.get(i + 1).copied());
                let valid = matches!(pair, (Some(h), Some(l))
                    if hex_value(h).is_some() && hex_value(l).is_some());
                if let (Some(h), Some(l)) = pair {
                    if let (Some(hv), Some(lv)) = (hex_value(h), hex_value(l)) {
                        if written < dst.len() {
                            dst[written] = hv * 16 + lv;
                            written += 1;
                        }
                    }
                }
                // Valid escape consumes both digits; invalid consumes
                // only the first and re-scans the second.
                i += if valid { 2 } else { 1 };
            }
        }
    }
    written
}

/// `GHOST_URL_decode_alloc`: allocates `4 * len + 1` upstream, decodes,
/// trims to `strlen + 1`; result stops at the first decoded NUL.
pub fn url_decode_alloc(src: &[u8]) -> Vec<u8> {
    let decoded_size_max = 4 * src.len() + 1;
    let mut buf = vec![0u8; decoded_size_max];
    url_decode(&mut buf, src);
    let decoded_size = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    buf.truncate(decoded_size);
    buf
}

pub fn url_decode_str(src: &str) -> String {
    String::from_utf8_lossy(&url_decode_alloc(src.as_bytes())).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn state_machine_cases() {
        assert_eq!(url_decode_str("file:///a%20b"), "file:///a b");
        assert_eq!(url_decode_str("%2f%2F"), "//");
        assert_eq!(url_decode_str("a%zzb"), "azb");
        assert_eq!(url_decode_str("a%2"), "a");
        assert_eq!(url_decode_str("a%"), "a");
        assert_eq!(url_decode_alloc(b"a%00b"), b"a".to_vec());
        let mut dst = [0u8; 3];
        assert_eq!(url_decode(&mut dst, b"abcdef"), 3);
        assert_eq!(&dst, b"abc");
    }
}
