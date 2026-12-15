//! Rust port of upstream Blender file `intern/opensubdiv/internal/base/opensubdiv_capi.cc` (commit 7d892b4e).
//! Bridge logic over local stand-ins; OpenSubdiv/GPU library calls are
//! named omissions where STATUS says so. No upstream code copied.

pub const ORIGINAL_PATH: &str = "intern/opensubdiv/internal/base/opensubdiv_capi.cc";
pub const ORIGINAL_LINES: u32 = 39;
pub const STATUS: &str = "written-partial: OpenSubdiv version macros from opensubdiv/version.h (OPENSUBDIV_VERSION_NUMBER/MAJOR/MINOR/PATCH/VERSION) not available; parsing logic ported, macro values are inputs";

//! Global init/cleanup (both no-ops upstream) and version decoding.

pub fn open_subdiv_init() {}
pub fn open_subdiv_cleanup() {}

/// Which version macro form the OpenSubdiv headers provided.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VersionSource<'a> {
    /// OPENSUBDIV_VERSION_NUMBER, used verbatim.
    Number(i32),
    /// OPENSUBDIV_VERSION_MAJOR/MINOR/PATCH.
    Components { major: i32, minor: i32, patch: i32 },
    /// OPENSUBDIV_VERSION string, e.g. "v3_6_0".
    Text(&'a str),
    /// No macro defined: upstream returns 0.
    None,
}

pub fn version_hex(source: VersionSource<'_>) -> i32 {
    match source {
        VersionSource::Number(n) => n,
        VersionSource::Components { major, minor, patch } => major * 10000 + minor * 100 + patch,
        VersionSource::Text(text) => {
            let text = text.strip_prefix('v').unwrap_or(text);
            let tokens: Vec<&str> =
                text.split('_').filter(|t| !t.is_empty()).collect();
            if tokens.len() == 3 {
                // atoi semantics: leading integer, 0 on failure.
                let atoi = |s: &str| -> i32 {
                    let mut end = 0;
                    for (i, c) in s.char_indices() {
                        if c.is_ascii_digit() || (i == 0 && (c == '-' || c == '+')) {
                            end = i + c.len_utf8();
                        } else { break; }
                    }
                    s[..end].parse().unwrap_or(0)
                };
                atoi(tokens[0]) * 10000 + atoi(tokens[1]) * 100 + atoi(tokens[2])
            } else {
                0
            }
        }
        VersionSource::None => 0,
    }
}

/// Entry point as in the original; without the library macros this is the
/// `VersionSource::None` branch (0), matching a header-less build.
pub fn open_subdiv_get_version_hex() -> i32 { version_hex(VersionSource::None) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn versions() {
        assert_eq!(version_hex(VersionSource::Components { major: 3, minor: 6, patch: 0 }), 30600);
        assert_eq!(version_hex(VersionSource::Text("v3_6_0")), 30600);
        assert_eq!(version_hex(VersionSource::Text("3_4_3")), 30403);
        assert_eq!(version_hex(VersionSource::Text("bogus")), 0);
        assert_eq!(version_hex(VersionSource::Number(30600)), 30600);
        assert_eq!(open_subdiv_get_version_hex(), 0);
    }
}
