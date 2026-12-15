//! Rust port of `extern/gtest/src/gtest-all.cc`.
//! Third-party: GoogleTest, Copyright Google Inc., BSD-3-Clause.
//! Original is a unity-build file including every gtest `.cc`; the Rust
//! analogue is the manifest of translation units plus a completeness check.
pub const ORIGINAL_PATH: &str = "extern/gtest/src/gtest-all.cc";
pub const ORIGINAL_LINES: u32 = 49;
pub const STATUS: &str = "written";

/// Header included first in the original, proving `gtest.h` compiles alone.
pub const UNITY_HEADER: &str = "gtest/gtest.h";

/// The `.cc` files pulled in by the unity build, in original order.
pub const UNITY_SOURCES: &[&str] = &[
    "src/gtest-assertion-result.cc",
    "src/gtest-death-test.cc",
    "src/gtest-filepath.cc",
    "src/gtest-matchers.cc",
    "src/gtest-port.cc",
    "src/gtest-printers.cc",
    "src/gtest-test-part.cc",
    "src/gtest-typed-test.cc",
    "src/gtest.cc",
];

pub fn is_unity_source(path: &str) -> bool { UNITY_SOURCES.contains(&path) }

/// (extra `.cc` files not in the unity list, unity files not available).
pub fn unity_diff<'a>(available: &[&'a str]) -> (Vec<&'a str>, Vec<&'static str>) {
    let extra: Vec<&str> = available.iter().copied()
        .filter(|p| p.ends_with(".cc") && !is_unity_source(p)
            && *p != "src/gtest-all.cc" && *p != "src/gtest_main.cc")
        .collect();
    let missing: Vec<&'static str> = UNITY_SOURCES.iter().copied()
        .filter(|p| !available.contains(p)).collect();
    (extra, missing)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unity_manifest() {
        assert_eq!(UNITY_SOURCES.len(), 9);
        assert!(is_unity_source("src/gtest.cc"));
        assert!(!is_unity_source("src/gtest_main.cc"));
        let (extra, missing) = unity_diff(UNITY_SOURCES);
        assert!(extra.is_empty() && missing.is_empty());
    }
}
