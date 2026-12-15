//! Rust port of upstream Blender `source/blender/blenfont/intern/blf_dir.cc`.
//! Upstream commit: 7d892b4e. Written, unverified; no build run.
//! Locates the sidecar metrics file (`.afm`, then `.pfm`) some Type1
//! fonts ship next to the font file itself.

pub const ORIGINAL_PATH: &str = "source/blender/blenfont/intern/blf_dir.cc";
pub const ORIGINAL_LINES: u32 = 61;
pub const STATUS: &str = "written";

/// Candidate metrics paths in probe order. Empty when there is no usable
/// extension: upstream overwrites exactly 3 chars after the final dot,
/// so `font.t1` yields nothing, `font.type1` yields `font.afm1`.
pub fn metrics_candidates(filepath: &str) -> Vec<String> {
    let Some(dot) = filepath.rfind('.') else { return Vec::new() };
    let ext = &filepath[dot + 1..];
    if ext.len() < 3 {
        return Vec::new();
    }
    let stem = &filepath[..=dot];
    let tail = &ext[3..];
    vec![format!("{stem}afm{tail}"), format!("{stem}pfm{tail}")]
}

/// First existing metrics file, `.afm` before `.pfm`. Existence is
/// injected so this stays testable and filesystem-free.
pub fn blf_dir_metrics_search(filepath: &str, exists: impl Fn(&str) -> bool) -> Option<String> {
    metrics_candidates(filepath).into_iter().find(|p| exists(p))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn candidates_and_probe_order() {
        assert_eq!(metrics_candidates("fonts/Serif.pfb"),
                   vec!["fonts/Serif.afm", "fonts/Serif.pfm"]);
        assert_eq!(metrics_candidates("font.type1"), vec!["font.afm1", "font.pfm1"]);
        assert!(metrics_candidates("font.t1").is_empty());
        assert!(metrics_candidates("noext").is_empty());
        assert_eq!(blf_dir_metrics_search("a.pfb", |_| true).unwrap(), "a.afm");
        assert_eq!(blf_dir_metrics_search("a.pfb", |p| p.ends_with(".pfm")).unwrap(), "a.pfm");
        assert_eq!(blf_dir_metrics_search("a.pfb", |_| false), None);
    }
}
