//! Rust port of `source/blender/makesdna/DNA_documentation.h`.
//!
//! The original header intentionally contains no definitions at all;
//! it is a documentation page about the DNA module. This file keeps
//! that contract — no types, no constants beyond the conversion
//! metadata — and records the substance of that page in own words:
//!
//! * DNA holds the type definitions that get serialized into .blend
//!   files. A build-time program scans the DNA headers for structs,
//!   and from them builds the encoded SDNA description (type names,
//!   member names, offsets) that is embedded in every saved file, so
//!   a later Blender version can reconstruct old data field by field.
//! * Structs that must not be written to disk can be excluded from
//!   the SDNA by marking them with two `#` lines directly before the
//!   definition. Such excluded structs may only be referenced from
//!   serialized structs through pointers (they are typically runtime
//!   caches that file loading clears or rebuilds).
//! * Function-pointer members are a historical sore spot: some were
//!   untyped, and the DNA parser special-cases them. Most now carry
//!   proper prototypes; a few are still called with varying argument
//!   types and remain loosely typed.
//! * The header search path for the scanner is a build-time define,
//!   which has to be updated if the DNA headers ever move.
//! * DNA itself has no external dependencies beyond system headers.
//! * Anyone adding members to DNA structs is directed to the
//!   instructions in the SDNA generation source file; layout changes
//!   are file-format changes and must stay loadable by older/newer
//!   versions through the reconstruction machinery.

#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_documentation.h";
pub const ORIGINAL_LINES: usize = 67;
pub const STATUS: &str = "written";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata_matches_original() {
        assert_eq!(ORIGINAL_PATH, "source/blender/makesdna/DNA_documentation.h");
        assert_eq!(ORIGINAL_LINES, 67);
        assert_eq!(STATUS, "written");
    }
}
