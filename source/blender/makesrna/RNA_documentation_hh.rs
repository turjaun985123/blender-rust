//! Documentation page anchor for the RNA module; no code is declared upstream.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/RNA_documentation.hh";
pub const ORIGINAL_LINES: usize = 11;
pub const STATUS: &str = "written";


/// Doxygen group this header belongs to.
pub const DOXYGEN_GROUP: &str = "RNA";
/// Doxygen page identifier.
pub const DOXYGEN_PAGE: &str = "makesrna";
/// Section identifier on that page.
pub const DOXYGEN_SECTION: &str = "aboutmakesrna";
/// One-line summary of the module role, in our own words.
pub const MODULE_SUMMARY: &str =
    "RNA defines and provides the access API to Blender data, encapsulating DNA.";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn anchors_are_stable() {
        assert_eq!(DOXYGEN_PAGE, "makesrna");
        assert!(MODULE_SUMMARY.contains("DNA"));
    }
}
