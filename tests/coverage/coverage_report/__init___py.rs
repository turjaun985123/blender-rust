//! Rust transcription of upstream
//! `tests/coverage/coverage_report/__init__.py`: the package re-exports
//! exactly two names — `report_as_html` from `.build_report` and `parse`
//! from `.parse`.

pub const ORIGINAL_PATH: &str = "tests/coverage/coverage_report/__init__.py";
pub const ORIGINAL_LINES: u32 = 6;
pub const STATUS: &str = "written";

/// Names re-exported by the package, with the submodule each comes from.
pub const RE_EXPORTS: &[(&str, &str)] = &[
    ("report_as_html", "build_report"),
    ("parse", "parse"),
];

/// Whether `name` is part of the package's public surface.
pub fn is_re_exported(name: &str) -> bool {
    RE_EXPORTS.iter().any(|(n, _)| *n == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn re_exports_match_original() {
        assert!(is_re_exported("report_as_html"));
        assert!(is_re_exported("parse"));
        assert!(!is_re_exported("build_summary"));
        assert_eq!(RE_EXPORTS.len(), 2);
    }
}
