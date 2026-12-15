//! Build entry point: the makesrna directory only delegates to its intern subdirectory.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/CMakeLists.txt";
pub const ORIGINAL_LINES: usize = 5;
pub const STATUS: &str = "written";


/// Subdirectories entered by this CMake file, in order.
pub const SUBDIRECTORIES: &[&str] = &["intern"];

/// Whether a named subdirectory is entered from here.
pub fn enters_subdirectory(name: &str) -> bool { SUBDIRECTORIES.contains(&name) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_intern_is_entered() {
        assert_eq!(SUBDIRECTORIES, ["intern"]);
        assert!(enters_subdirectory("intern"));
        assert!(!enters_subdirectory("rna_cleanup"));
    }
}
